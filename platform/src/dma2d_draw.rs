//! DMA2D-accelerated overlay drawing with built-in 90° CCW rotation.
//!
//! All public methods accept **landscape** widget coordinates (800×480) and
//! internally rotate to portrait framebuffer coordinates (480×800).
//!
//! This module bypasses the `Renderer` trait pipeline entirely, writing
//! directly to the SDRAM framebuffer via DMA2D hardware operations.

use crate::blit::PixelFmt;
use crate::dma2d::Dma2dBlitter;
use crate::hwcore::surface::BackBuffer;
use rlvgl_core::packed_font::PackedFont;
use rlvgl_core::widget::{Color, Rect};

/// Minimum pixel count before using DMA2D instead of CPU.
const DMA2D_THRESHOLD: u32 = 64;

/// Context for overlay rendering on a portrait framebuffer.
///
/// All public methods accept **landscape** widget coordinates (800×480) and
/// internally rotate to portrait FB coordinates (480×800).
/// Uses DMA2D hardware for bulk operations and CPU for small ones.
pub struct Dma2dOverlayCtx {
    /// Back-buffer base address in SDRAM. Private: only [`Self::new`]'s
    /// contract makes it valid (DISCO ERRATA-004 item F).
    fb: *mut u8,
    /// Bytes per framebuffer row (fb_w × 4 for ARGB8888).
    pub fb_stride: u32,
    /// Portrait framebuffer width (480 on STM32H747I-DISCO).
    pub fb_w: u32,
    /// Portrait framebuffer height (800 on STM32H747I-DISCO).
    pub fb_h: u32,
    /// When `true`, EoR gate confirmed safe write window — skip per-row delay.
    pub eor_gated: bool,
    /// DWT cycles waited for EoR (diagnostic). u32::MAX = timeout.
    pub eor_wait_cycles: u32,
    /// Optional DMA2D blitter for hardware-accelerated fills and blends.
    /// Raw pointer to avoid lifetime propagation; private so that only
    /// [`Self::new`]'s contract can supply it (DISCO ERRATA-004 item F).
    dma2d: Option<*mut Dma2dBlitter>,
}

impl Dma2dOverlayCtx {
    /// Create an overlay context for a portrait ARGB8888 framebuffer.
    ///
    /// `eor_gated` starts `false` and `eor_wait_cycles` at 0.
    ///
    /// # Safety
    ///
    /// `fb` must be 4-byte aligned and valid for reads and writes of
    /// `fb_stride * fb_h` bytes, with `fb_stride >= fb_w * 4`, and must stay
    /// valid for the context's lifetime. If `dma2d` is `Some`, it must point
    /// to a live [`Dma2dBlitter`] that nothing else uses while this context
    /// exists, and DMA2D must be able to reach `fb`.
    pub unsafe fn new(
        fb: *mut u8,
        fb_stride: u32,
        fb_w: u32,
        fb_h: u32,
        dma2d: Option<*mut Dma2dBlitter>,
    ) -> Self {
        Self {
            fb,
            fb_stride,
            fb_w,
            fb_h,
            eor_gated: false,
            eor_wait_cycles: 0,
            dma2d,
        }
    }

    /// Back-buffer base address this context draws into.
    pub fn fb(&self) -> *mut u8 {
        self.fb
    }

    /// Whether a DMA2D blitter is attached for hardware acceleration.
    pub fn has_dma2d(&self) -> bool {
        self.dma2d.is_some()
    }

    // ── Coordinate rotation ────────────────────────────────────────────

    /// Rotate a landscape widget rect to portrait FB coordinates.
    /// Returns `(fb_x, fb_y, fb_w, fb_h)` or `None` if fully off-screen.
    fn rotate_clip(&self, wx: i32, wy: i32, ww: i32, wh: i32) -> Option<(i32, i32, i32, i32)> {
        let mut fx = self.fb_w as i32 - wy - wh;
        let fy = wx;
        let mut fw = wh;
        let fh = ww;

        if fw <= 0 || fh <= 0 {
            return None;
        }

        // Clip left
        if fx < 0 {
            fw += fx;
            fx = 0;
        }
        // Clip right
        if fx + fw > self.fb_w as i32 {
            fw = self.fb_w as i32 - fx;
        }
        if fw <= 0 {
            return None;
        }
        // Clip top/bottom
        if fy < 0 || fy + fh > self.fb_h as i32 {
            return None;
        }

        Some((fx, fy, fw, fh))
    }

    /// Pointer to a pixel at portrait FB coordinates.
    #[inline]
    fn fb_ptr(&self, fx: i32, fy: i32) -> *mut u8 {
        // SAFETY: `Dma2dOverlayCtx::new`'s contract makes `self.fb` cover
        // `fb_stride * fb_h` bytes; every caller passes coordinates already clipped
        // to the portrait frame, so the offset stays in bounds.
        unsafe {
            self.fb
                .add(fy as usize * self.fb_stride as usize + fx as usize * 4)
        }
    }

    // ── Rectangle fills ────────────────────────────────────────────────

    /// Fill a landscape-coordinate rectangle with solid color.
    /// Uses DMA2D R2M fill for large areas, CPU writes for small ones.
    ///
    /// Hidden from rustdoc during the typed-API migration. Prefer
    /// [`Self::fill_rect_rotated_typed`]; this raw entry point reads
    /// `self.fb` directly and is removed in Step 9 of the
    /// Register-Mashing Discipline migration.
    #[doc(hidden)]
    pub fn fill_rect_rotated(&mut self, wx: i32, wy: i32, ww: i32, wh: i32, color: Color) {
        if let Some((fx, fy, fw, fh)) = self.rotate_clip(wx, wy, ww, wh) {
            let argb = color.to_argb8888();

            // Use DMA2D for large fills
            if fw as u32 * fh as u32 >= DMA2D_THRESHOLD
                && let Some(dma2d_ptr) = self.dma2d
            {
                let dst = self.fb_ptr(fx, fy);
                // SAFETY: `dma2d_ptr` is live per `Dma2dOverlayCtx::new`'s contract; `dst` is
                // the clipped `fw` x `fh` rectangle inside the frame, and `fill_raw` blocks
                // until DMA2D finishes, so nothing else touches it meanwhile.
                unsafe {
                    (*dma2d_ptr).fill_raw(
                        dst,
                        self.fb_stride,
                        fw as u32,
                        fh as u32,
                        argb,
                        PixelFmt::Argb8888,
                    );
                }
                return;
            }

            // CPU fallback for small fills or when DMA2D unavailable
            for row in 0..fh {
                let ptr = self.fb_ptr(fx, fy + row).cast::<u32>();
                for col in 0..fw {
                    // SAFETY: `ptr` is row `fy + row` of the clipped rectangle and `col < fw`,
                    // so the 4-byte write stays inside the frame.
                    unsafe { ptr.add(col as usize).write_volatile(argb) };
                }
                if !self.eor_gated {
                    cortex_m::asm::delay(1000);
                }
            }
        }
    }

    /// CPU source-over blend of a single pixel at portrait FB coordinates.
    /// Faster than DMA2D for 1×1 operations (avoids register setup overhead).
    fn blend_pixel_cpu(&self, fx: i32, fy: i32, color: Color) {
        if fx < 0 || fx >= self.fb_w as i32 || fy < 0 || fy >= self.fb_h as i32 {
            return;
        }
        let alpha = color.3 as u16;
        if alpha == 0 {
            return;
        }
        let ptr = self.fb_ptr(fx, fy);
        // SAFETY: `ptr` addresses a pixel bounds-checked above; ARGB8888 pixels
        // are 4-byte aligned because `fb` is (constructor contract).
        unsafe {
            if alpha == 255 {
                let argb = color.to_argb8888();
                ptr.cast::<u32>().write_volatile(argb);
            } else {
                let inv = 255 - alpha;
                let bg_b = *ptr.add(0) as u16;
                let bg_g = *ptr.add(1) as u16;
                let bg_r = *ptr.add(2) as u16;
                *ptr.add(0) = ((color.2 as u16 * alpha + bg_b * inv) / 255) as u8;
                *ptr.add(1) = ((color.1 as u16 * alpha + bg_g * inv) / 255) as u8;
                *ptr.add(2) = ((color.0 as u16 * alpha + bg_r * inv) / 255) as u8;
                *ptr.add(3) = 0xFF;
            }
        }
    }

    /// Blend a single pixel at landscape widget coordinates.
    fn blend_pixel_rotated(&self, wx: i32, wy: i32, color: Color) {
        let fx = self.fb_w as i32 - 1 - wy;
        let fy = wx;
        self.blend_pixel_cpu(fx, fy, color);
    }

    // ── Rounded rectangles ─────────────────────────────────────────────

    /// Fill a rounded rectangle via CPU fills + AA fringe blends.
    ///
    /// Hidden during typed-API migration; use [`Self::fill_rounded_rect_hw_typed`].
    #[doc(hidden)]
    pub fn fill_rounded_rect_hw(&mut self, rect: Rect, color: Color, radius: u8) {
        let r = (radius as i32).min(rect.width / 2).min(rect.height / 2);
        if r <= 0 {
            self.fill_rect_rotated(rect.x, rect.y, rect.width, rect.height, color);
            return;
        }

        // Body: full-width strip between top-radius and bottom-radius
        if rect.height - 2 * r > 0 {
            self.fill_rect_rotated(rect.x, rect.y + r, rect.width, rect.height - 2 * r, color);
        }

        // Top strip between corners
        if rect.width - 2 * r > 0 {
            self.fill_rect_rotated(rect.x + r, rect.y, rect.width - 2 * r, r, color);
            // Bottom strip
            self.fill_rect_rotated(
                rect.x + r,
                rect.y + rect.height - r,
                rect.width - 2 * r,
                r,
                color,
            );
        }

        // Corner arcs: per-pixel fill with correct distance formula
        // for each corner. Arc center is at (r, r) offset from each corner.
        let r2 = (r * r) as u32;
        for cy in 0..r {
            for cx in 0..r {
                // Top-left: arc center at (+r, +r), distance = (r-cx, r-cy)
                let d2_tl = ((r - cx) * (r - cx) + (r - cy) * (r - cy)) as u32;
                if d2_tl <= r2 {
                    self.blend_pixel_rotated(rect.x + cx, rect.y + cy, color);
                }
                // Top-right: arc center at (width-r, +r), distance = (cx, r-cy)
                let d2_tr = (cx * cx + (r - cy) * (r - cy)) as u32;
                if d2_tr <= r2 {
                    self.blend_pixel_rotated(rect.x + rect.width - r + cx, rect.y + cy, color);
                }
                // Bottom-left: arc center at (+r, height-r), distance = (r-cx, cy)
                let d2_bl = ((r - cx) * (r - cx) + cy * cy) as u32;
                if d2_bl <= r2 {
                    self.blend_pixel_rotated(rect.x + cx, rect.y + rect.height - r + cy, color);
                }
                // Bottom-right: arc center at (width-r, height-r), distance = (cx, cy)
                let d2_br = (cx * cx + cy * cy) as u32;
                if d2_br <= r2 {
                    self.blend_pixel_rotated(
                        rect.x + rect.width - r + cx,
                        rect.y + rect.height - r + cy,
                        color,
                    );
                }
            }
        }
    }

    // ── Borders ────────────────────────────────────────────────────────

    /// Draw a straight (non-rounded) border via 4 DMA2D fills.
    ///
    /// Hidden during typed-API migration; use [`Self::draw_border_hw_typed`].
    #[doc(hidden)]
    pub fn draw_border_hw(&mut self, rect: Rect, color: Color, width: u8) {
        let w = width as i32;
        if w == 0 {
            return;
        }
        // Top
        self.fill_rect_rotated(rect.x, rect.y, rect.width, w, color);
        // Bottom
        self.fill_rect_rotated(rect.x, rect.y + rect.height - w, rect.width, w, color);
        // Left
        self.fill_rect_rotated(rect.x, rect.y + w, w, rect.height - 2 * w, color);
        // Right
        self.fill_rect_rotated(
            rect.x + rect.width - w,
            rect.y + w,
            w,
            rect.height - 2 * w,
            color,
        );
    }

    /// Draw a rounded border via CPU fills + AA fringe.
    ///
    /// Hidden during typed-API migration; use [`Self::draw_rounded_border_hw_typed`].
    #[doc(hidden)]
    pub fn draw_rounded_border_hw(
        &mut self,
        rect: Rect,
        color: Color,
        border_width: u8,
        radius: u8,
    ) {
        let bw = border_width as i32;
        if bw == 0 {
            return;
        }
        let rout = (radius as i32).min(rect.width / 2).min(rect.height / 2);
        if rout <= 0 {
            self.draw_border_hw(rect, color, border_width);
            return;
        }
        let rin = (rout - bw).max(0);
        let base_alpha = color.3 as u16;

        // Corner arcs (ring between outer and inner radius)
        for dy in 0..rout {
            let (out_dx, out_frac) = arc_dx(rout, dy);
            let (in_dx, in_frac) = if rin > 0 { arc_dx(rin, dy) } else { (0, 0) };

            let ring_w = out_dx - in_dx;
            if ring_w > 0 {
                self.fill_rect_rotated(rect.x + rout - out_dx, rect.y + dy, ring_w, 1, color);
                self.fill_rect_rotated(
                    rect.x + rect.width - rout + in_dx,
                    rect.y + dy,
                    ring_w,
                    1,
                    color,
                );
                self.fill_rect_rotated(
                    rect.x + rout - out_dx,
                    rect.y + rect.height - 1 - dy,
                    ring_w,
                    1,
                    color,
                );
                self.fill_rect_rotated(
                    rect.x + rect.width - rout + in_dx,
                    rect.y + rect.height - 1 - dy,
                    ring_w,
                    1,
                    color,
                );
            }

            // Outer AA fringe
            if out_frac > 0 {
                let aa = Color(
                    color.0,
                    color.1,
                    color.2,
                    ((out_frac as u16 * base_alpha) / 255) as u8,
                );
                self.blend_pixel_rotated(rect.x + rout - out_dx - 1, rect.y + dy, aa);
                self.blend_pixel_rotated(rect.x + rect.width - rout + out_dx, rect.y + dy, aa);
                self.blend_pixel_rotated(
                    rect.x + rout - out_dx - 1,
                    rect.y + rect.height - 1 - dy,
                    aa,
                );
                self.blend_pixel_rotated(
                    rect.x + rect.width - rout + out_dx,
                    rect.y + rect.height - 1 - dy,
                    aa,
                );
            }

            // Inner AA fringe
            if in_dx > 0 && in_frac > 0 {
                let aa = Color(
                    color.0,
                    color.1,
                    color.2,
                    (((255 - in_frac as u16) * base_alpha) / 255) as u8,
                );
                self.blend_pixel_rotated(rect.x + rout - in_dx, rect.y + dy, aa);
                self.blend_pixel_rotated(rect.x + rect.width - rout + in_dx - 1, rect.y + dy, aa);
                self.blend_pixel_rotated(rect.x + rout - in_dx, rect.y + rect.height - 1 - dy, aa);
                self.blend_pixel_rotated(
                    rect.x + rect.width - rout + in_dx - 1,
                    rect.y + rect.height - 1 - dy,
                    aa,
                );
            }
        }

        // Straight border segments between corners
        let straight_h = rect.height - 2 * rout;
        if straight_h > 0 {
            self.fill_rect_rotated(rect.x, rect.y + rout, bw, straight_h, color);
            self.fill_rect_rotated(
                rect.x + rect.width - bw,
                rect.y + rout,
                bw,
                straight_h,
                color,
            );
        }
        let straight_w = rect.width - 2 * rout;
        if straight_w > 0 {
            self.fill_rect_rotated(rect.x + rout, rect.y, straight_w, bw, color);
            self.fill_rect_rotated(
                rect.x + rout,
                rect.y + rect.height - bw,
                straight_w,
                bw,
                color,
            );
        }
    }

    // ── Text rendering ─────────────────────────────────────────────────

    /// Render a single glyph at landscape (gx, gy) using DMA2D A8 blend.
    ///
    /// `glyph_data` is the raw A8 alpha bitmap (row-major, `gw × gh`).
    /// `scratch` is a caller-provided buffer in DMA2D-accessible memory
    /// (SDRAM) for the rotated A8 data. Must be ≥ `gw * gh` bytes.
    ///
    /// Hidden during typed-API migration; use [`Self::draw_glyph_rotated_typed`].
    #[doc(hidden)]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_glyph_rotated(
        &mut self,
        gx: i32,
        gy: i32,
        glyph_data: &[u8],
        gw: u32,
        gh: u32,
        fg_color: Color,
        scratch: &mut [u8],
    ) {
        let total = (gw * gh) as usize;
        if total == 0 || total > scratch.len() || glyph_data.len() < total {
            return;
        }

        // Rotated FB destination
        let fx = self.fb_w as i32 - gy - gh as i32;
        let fy = gx;

        // Clip check
        if fx < 0
            || fy < 0
            || fx + gh as i32 > self.fb_w as i32
            || fy + gw as i32 > self.fb_h as i32
        {
            return;
        }

        // Rotate A8 bitmap 90° CCW into scratch buffer.
        // Original pixel at (col, row) → rotated at (col * gh + (gh - 1 - row)).
        // Rotated dimensions: gh wide × gw tall.
        for row in 0..gh as usize {
            for col in 0..gw as usize {
                let src_alpha = glyph_data[row * gw as usize + col];
                scratch[col * gh as usize + (gh as usize - 1 - row)] = src_alpha;
            }
        }

        // Rotated glyph dimensions: gh wide × gw tall
        let rot_w = gh;
        let rot_h = gw;

        // Use DMA2D A8 blend for large glyphs
        if rot_w * rot_h >= DMA2D_THRESHOLD
            && let Some(dma2d_ptr) = self.dma2d
        {
            // Pre-modulate scratch alpha by fg_color.3 if not fully opaque
            if fg_color.3 != 255 {
                let base = fg_color.3 as u16;
                for a in scratch[..(rot_w * rot_h) as usize].iter_mut() {
                    *a = ((*a as u16 * base) / 255) as u8;
                }
            }
            let fg_rgb =
                ((fg_color.0 as u32) << 16) | ((fg_color.1 as u32) << 8) | (fg_color.2 as u32);
            let dst = self.fb_ptr(fx, fy);
            // SAFETY: `dma2d_ptr` is live per the constructor contract; `scratch` holds
            // `rot_w * rot_h` A8 bytes; `dst` is the clipped rectangle inside the frame;
            // `blend_a8_color` blocks until DMA2D finishes.
            unsafe {
                (*dma2d_ptr).blend_a8_color(
                    scratch.as_ptr(),
                    rot_w,
                    rot_h,
                    fg_rgb,
                    dst,
                    self.fb_stride,
                );
            }
            return;
        }

        // CPU source-over blend fallback
        let alpha_base = fg_color.3 as u16;
        for rot_row in 0..gw as usize {
            for rot_col in 0..gh as usize {
                let a8 = scratch[rot_row * gh as usize + rot_col] as u16;
                if a8 == 0 {
                    continue;
                }
                let alpha = (a8 * alpha_base) / 255;
                let px = fx + rot_col as i32;
                let py = fy + rot_row as i32;
                if px < 0 || px >= self.fb_w as i32 || py < 0 || py >= self.fb_h as i32 {
                    continue;
                }
                let ptr = self.fb_ptr(px, py);
                // SAFETY: `(px, py)` was bounds-checked above, so `ptr` addresses one
                // aligned ARGB8888 pixel inside the frame.
                unsafe {
                    if alpha >= 255 {
                        let argb = fg_color.to_argb8888();
                        ptr.cast::<u32>().write_volatile(argb);
                    } else {
                        let inv = 255 - alpha;
                        let bg_b = *ptr.add(0) as u16;
                        let bg_g = *ptr.add(1) as u16;
                        let bg_r = *ptr.add(2) as u16;
                        *ptr.add(0) = ((fg_color.2 as u16 * alpha + bg_b * inv) / 255) as u8;
                        *ptr.add(1) = ((fg_color.1 as u16 * alpha + bg_g * inv) / 255) as u8;
                        *ptr.add(2) = ((fg_color.0 as u16 * alpha + bg_r * inv) / 255) as u8;
                        *ptr.add(3) = 0xFF;
                    }
                }
            }
        }
    }

    /// Render a string at landscape (x, y) using DMA2D glyph blending.
    ///
    /// `scratch` must be in DMA2D-accessible memory (SDRAM), ≥ 512 bytes.
    ///
    /// Hidden during typed-API migration; use [`Self::draw_str_rotated_typed`].
    #[doc(hidden)]
    pub fn draw_str_rotated(
        &mut self,
        font: &PackedFont,
        x: i32,
        y: i32,
        text: &str,
        color: Color,
        scratch: &mut [u8],
    ) {
        let mut cx = x;
        for ch in text.chars() {
            if let Some(glyph) = font.glyph(ch) {
                let gw = glyph.width as u32;
                let gh = glyph.height as u32;
                let off = glyph.offset as usize;
                let total = (gw * gh) as usize;

                // Position glyph relative to baseline using ymin
                let gy = y + font.ascent as i32 - glyph.ymin as i32 - gh as i32;

                if total > 0
                    && total <= scratch.len()
                    && let Some(data) = font.data.get(off..off + total)
                {
                    self.draw_glyph_rotated(cx, gy, data, gw, gh, color, scratch);
                }
                cx += (glyph.advance_fp16 as i32 + 8) >> 4;
            } else {
                cx += font.height as i32 / 2;
            }
        }
    }
}

// ── Arc math (copied from core/src/draw.rs) ────────────────────────────

/// Integer square root (floor).
fn isqrt(n: u32) -> u32 {
    if n == 0 {
        return 0;
    }
    let mut x = n;
    let mut y = x.div_ceil(2);
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}

/// Arc x-extent at row `dy` for radius `r`. Returns (integer_dx, 0-255 frac).
fn arc_dx(r: i32, dy: i32) -> (i32, u8) {
    let r4 = r as u32 * 4;
    let dy4 = dy as u32 * 4 + 2;
    let sq = r4 * r4;
    let dysq = dy4 * dy4;
    if dysq >= sq {
        return (0, 0);
    }
    let dx4 = isqrt(sq - dysq);
    let dx_int = (dx4 / 4) as i32;
    let frac = (dx4 % 4) as u8 * 64;
    (dx_int, frac)
}

// ── Typed entry points ─────────────────────────────────────────────────
//
// Step 4 of the Register-Mashing Discipline migration. Each `*_typed`
// method takes a `&mut BackBuffer<'_>` borrow and delegates to the raw
// `self.fb`-using implementation above. The borrow argument carries no
// runtime weight (a debug-only geometry assertion confirms the caller
// targeted the same framebuffer the context was built around) but
// enforces the borrow contract at the call site:
//
//   * the caller must hold the back buffer's `&mut` for the duration of
//     the call, so an `InFlight<_, BackBuffer<_>>` cannot be alive
//     simultaneously,
//   * any concurrent overlay draw on the same buffer is rejected with
//     E0499 (cannot borrow `back` as mutable more than once).
//
// The raw entry points remain available (now `#[doc(hidden)]`); call
// sites migrate file-by-file in Steps 4b / 4c. The struct shape is
// unchanged this step — the lifetime-parametric `Dma2dOverlayCtx<'a>`
// rewrite that holds the typed handle internally lands once all callers
// use the typed entry points.

#[inline]
fn assert_back_matches(ctx: &Dma2dOverlayCtx, back: &BackBuffer<'_>) {
    debug_assert_eq!(
        ctx.fb as u32,
        back.dma_addr().raw(),
        "BackBuffer must reference the same framebuffer as the Dma2dOverlayCtx"
    );
    debug_assert_eq!(
        ctx.fb_w,
        back.width(),
        "BackBuffer width disagrees with Dma2dOverlayCtx::fb_w"
    );
    debug_assert_eq!(
        ctx.fb_h,
        back.height(),
        "BackBuffer height disagrees with Dma2dOverlayCtx::fb_h"
    );
    debug_assert_eq!(
        ctx.fb_stride,
        back.stride_bytes(),
        "BackBuffer stride disagrees with Dma2dOverlayCtx::fb_stride"
    );
}

impl Dma2dOverlayCtx {
    /// Typed counterpart of [`Self::fill_rect_rotated`].
    ///
    /// The `back` borrow asserts at the call site that the caller holds
    /// the destination back buffer mutably for the duration of this
    /// overlay draw — preventing concurrent DMA submissions or CPU
    /// access on the same buffer (rustc rejects either with E0499).
    #[inline]
    pub fn fill_rect_rotated_typed(
        &mut self,
        back: &mut BackBuffer<'_>,
        wx: i32,
        wy: i32,
        ww: i32,
        wh: i32,
        color: Color,
    ) {
        assert_back_matches(self, back);
        self.fill_rect_rotated(wx, wy, ww, wh, color);
    }

    /// Typed counterpart of [`Self::fill_rounded_rect_hw`].
    #[inline]
    pub fn fill_rounded_rect_hw_typed(
        &mut self,
        back: &mut BackBuffer<'_>,
        rect: Rect,
        color: Color,
        radius: u8,
    ) {
        assert_back_matches(self, back);
        self.fill_rounded_rect_hw(rect, color, radius);
    }

    /// Typed counterpart of [`Self::draw_border_hw`].
    #[inline]
    pub fn draw_border_hw_typed(
        &mut self,
        back: &mut BackBuffer<'_>,
        rect: Rect,
        color: Color,
        width: u8,
    ) {
        assert_back_matches(self, back);
        self.draw_border_hw(rect, color, width);
    }

    /// Typed counterpart of [`Self::draw_rounded_border_hw`].
    #[inline]
    pub fn draw_rounded_border_hw_typed(
        &mut self,
        back: &mut BackBuffer<'_>,
        rect: Rect,
        color: Color,
        border_width: u8,
        radius: u8,
    ) {
        assert_back_matches(self, back);
        self.draw_rounded_border_hw(rect, color, border_width, radius);
    }

    /// Typed counterpart of [`Self::draw_glyph_rotated`].
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_glyph_rotated_typed(
        &mut self,
        back: &mut BackBuffer<'_>,
        gx: i32,
        gy: i32,
        glyph_data: &[u8],
        gw: u32,
        gh: u32,
        fg_color: Color,
        scratch: &mut [u8],
    ) {
        assert_back_matches(self, back);
        self.draw_glyph_rotated(gx, gy, glyph_data, gw, gh, fg_color, scratch);
    }

    /// Typed counterpart of [`Self::draw_str_rotated`].
    #[inline]
    #[allow(clippy::too_many_arguments)]
    pub fn draw_str_rotated_typed(
        &mut self,
        back: &mut BackBuffer<'_>,
        font: &PackedFont,
        x: i32,
        y: i32,
        text: &str,
        color: Color,
        scratch: &mut [u8],
    ) {
        assert_back_matches(self, back);
        self.draw_str_rotated(font, x, y, text, color, scratch);
    }
}
