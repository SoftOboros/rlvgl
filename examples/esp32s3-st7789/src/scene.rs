//! The example's rlvgl scene and its banded renderer.
//!
//! [`Scene`] is a small widget tree: a [`Container`] background, two [`Led`]
//! "eyes", a [`Label`] and a [`Bar`]. It draws only through rlvgl's
//! [`Renderer`] trait and the widgets' own `draw` code, never by writing
//! pixels itself (PANEL-00 INV-PANEL-8).
//!
//! # Memory: bands, not a full frame
//!
//! A full 240x240 frame of rlvgl [`Color`] values (4 bytes each) is about
//! 230 KB, most of the ESP32-S3's internal data RAM. The ST7789 holds its own
//! frame memory, so the example never needs a whole frame on the MCU side.
//! [`present`] instead renders the scene once per horizontal band of
//! [`BAND_ROWS`] rows into a [`BAND_PIXELS`]-pixel buffer (about 23 KB) and
//! flushes each band as its own window. [`BandRenderer`] clips every draw call
//! to the current band, so redrawing the whole tree per band paints each
//! panel pixel exactly once on the bus. The cost is rendering the tree ten
//! times per frame, which is cheap for a tree this small.
//!
//! This module depends only on rlvgl crates and builds for the host; the
//! flush callback is where the caller attaches `St7789Display::try_flush`.
//!
//! Provenance: the navy background color and the position, size and color of
//! the two eye squares ([`BACKGROUND`], [`LEFT_EYE`], [`RIGHT_EYE`], [`EYE`])
//! are adapted from the maxi-tools/rlvgl fork, crate `platform-esp32s3`
//! (example `aibi_face_demo`, which filled a framebuffer by hand), by Maxi Boch
//! (GitHub `maxiboch`), taken under its `MIT OR Apache-2.0` declaration by
//! rlvgl's MIT election (PANEL-00 §9, INV-PANEL-10). Here they are drawn
//! through rlvgl widgets; the label and the bar are this example's own.

use alloc::string::String;

use rlvgl_core::bitmap_font::FONT_6X10;
use rlvgl_core::renderer::Renderer;
use rlvgl_core::widget::{Color, Rect, Widget};
use rlvgl_widgets::bar::Bar;
use rlvgl_widgets::container::Container;
use rlvgl_widgets::label::Label;
use rlvgl_widgets::led::Led;

use crate::board::{PANEL_HEIGHT, PANEL_WIDTH};

/// Rows per band. 240 / 24 gives ten equal bands.
pub const BAND_ROWS: u16 = 24;
/// Pixels in one full band: [`PANEL_WIDTH`] × [`BAND_ROWS`].
pub const BAND_PIXELS: usize = PANEL_WIDTH as usize * BAND_ROWS as usize;

/// Background color of the scene (navy, the fork demo's background).
pub const BACKGROUND: Color = Color(0, 0, 128, 255);
/// Color of the two "eye" LEDs.
pub const EYE: Color = Color(255, 255, 255, 255);
/// Color of the label text.
pub const TEXT: Color = Color(255, 255, 255, 255);
/// Color of the bar's track.
pub const TRACK: Color = Color(64, 64, 64, 255);
/// Color of the bar's indicator.
pub const INDICATOR: Color = Color(0, 255, 0, 255);
/// Color a band is cleared to before the scene draws into it. Distinct from
/// every scene color, so a band the scene failed to draw is visible.
pub const CLEAR: Color = Color(0, 0, 0, 255);

/// Bounds of the left eye LED.
pub const LEFT_EYE: Rect = Rect {
    x: 60,
    y: 60,
    width: 40,
    height: 40,
};
/// Bounds of the right eye LED.
pub const RIGHT_EYE: Rect = Rect {
    x: 140,
    y: 60,
    width: 40,
    height: 40,
};
/// Bounds of the label.
pub const LABEL: Rect = Rect {
    x: 60,
    y: 140,
    width: 120,
    height: 12,
};
/// Text shown by the label.
pub const LABEL_TEXT: &str = "rlvgl ST7789";
/// Bounds of the progress bar.
pub const BAR: Rect = Rect {
    x: 20,
    y: 200,
    width: 200,
    height: 16,
};
/// Range maximum of the progress bar; its minimum is 0.
pub const BAR_MAX: i32 = 100;

/// The example's widget tree.
pub struct Scene {
    background: Container,
    left_eye: Led,
    right_eye: Led,
    label: Label,
    bar: Bar,
}

impl Scene {
    /// Build the scene with the bar at `progress` (clamped to `0..=BAR_MAX`).
    pub fn new(progress: i32) -> Self {
        let mut background = Container::new(Rect {
            x: 0,
            y: 0,
            width: PANEL_WIDTH as i32,
            height: PANEL_HEIGHT as i32,
        });
        background.style.bg_color = BACKGROUND;

        let eye = |bounds| {
            let mut led = Led::new(bounds);
            led.set_color(EYE);
            led.style.bg_color = BACKGROUND;
            led
        };

        let mut label = Label::new(String::from(LABEL_TEXT), LABEL);
        label.style.bg_color = BACKGROUND;
        label.set_text_color(TEXT);

        let mut bar = Bar::new(BAR, 0, BAR_MAX);
        bar.style.bg_color = TRACK;
        bar.indicator_color = INDICATOR;
        bar.set_value(progress);

        Self {
            background,
            left_eye: eye(LEFT_EYE),
            right_eye: eye(RIGHT_EYE),
            label,
            bar,
        }
    }

    /// Set the bar's value (clamped to `0..=BAR_MAX`).
    pub fn set_progress(&mut self, progress: i32) {
        self.bar.set_value(progress);
    }

    /// Draw every widget, back to front, through `renderer`.
    pub fn draw(&self, renderer: &mut dyn Renderer) {
        self.background.draw(renderer);
        self.left_eye.draw(renderer);
        self.right_eye.draw(renderer);
        self.label.draw(renderer);
        self.bar.draw(renderer);
    }
}

/// [`Renderer`] that writes into one horizontal band of the panel.
///
/// The band covers panel rows `top .. top + rows` and all columns. Draw calls
/// use panel coordinates and are clipped to the band.
pub struct BandRenderer<'a> {
    pixels: &'a mut [Color],
    width: i32,
    top: i32,
    rows: i32,
}

impl<'a> BandRenderer<'a> {
    /// Wrap `pixels` (row-major, `width` per row) as panel rows starting at
    /// `top`. The band's height is `pixels.len() / width`.
    pub fn new(pixels: &'a mut [Color], width: u16, top: u16) -> Self {
        let width = i32::from(width.max(1));
        let rows = (pixels.len() / width as usize) as i32;
        Self {
            pixels,
            width,
            top: i32::from(top),
            rows,
        }
    }

    /// Clip `rect` (panel coordinates) to the band; returns band-local
    /// `(x0, y0, x1, y1)` with exclusive ends, or `None` if nothing is left.
    fn clip(&self, rect: Rect) -> Option<(usize, usize, usize, usize)> {
        let x0 = rect.x.max(0);
        let x1 = rect.x.saturating_add(rect.width).min(self.width);
        let y0 = rect.y.max(self.top);
        let y1 = rect.y.saturating_add(rect.height).min(self.top + self.rows);
        if x0 >= x1 || y0 >= y1 {
            return None;
        }
        Some((
            x0 as usize,
            (y0 - self.top) as usize,
            x1 as usize,
            (y1 - self.top) as usize,
        ))
    }

    fn row(&mut self, y: usize, x0: usize, x1: usize) -> &mut [Color] {
        let start = y * self.width as usize;
        &mut self.pixels[start + x0..start + x1]
    }
}

/// Source-over blend of `src` onto `dst`; the result is opaque.
fn blend(dst: Color, src: Color) -> Color {
    let a = u16::from(src.3);
    let inv = 255 - a;
    let mix = |s: u8, d: u8| ((u16::from(s) * a + u16::from(d) * inv) / 255) as u8;
    Color(mix(src.0, dst.0), mix(src.1, dst.1), mix(src.2, dst.2), 255)
}

impl Renderer for BandRenderer<'_> {
    fn fill_rect(&mut self, rect: Rect, color: Color) {
        if let Some((x0, y0, x1, y1)) = self.clip(rect) {
            for y in y0..y1 {
                self.row(y, x0, x1).fill(color);
            }
        }
    }

    fn blend_rect(&mut self, rect: Rect, color: Color) {
        match color.3 {
            0 => {}
            255 => self.fill_rect(rect, color),
            _ => {
                if let Some((x0, y0, x1, y1)) = self.clip(rect) {
                    for y in y0..y1 {
                        for px in self.row(y, x0, x1) {
                            *px = blend(*px, color);
                        }
                    }
                }
            }
        }
    }

    /// Draw `text` in rlvgl's built-in 6x10 bitmap font with its baseline
    /// at `position.1`.
    fn draw_text(&mut self, position: (i32, i32), text: &str, color: Color) {
        let top = position.1 - FONT_6X10.scaled_height();
        FONT_6X10.draw_str(self, position.0, top, text, color);
    }
}

/// Render `scene` band by band into `band` and pass each band to `flush`.
///
/// Bands run top to bottom and tile the panel exactly once: band `i` covers
/// rows `i * BAND_ROWS` up to the next band or the panel's last row, across
/// the full panel width. Each band is cleared to [`CLEAR`] before the scene
/// draws into it. `flush` receives the band's window and its pixels
/// (`width × rows` of them); the first error it returns stops the frame and
/// is returned unchanged.
pub fn present<E>(
    scene: &Scene,
    band: &mut [Color; BAND_PIXELS],
    mut flush: impl FnMut(Rect, &[Color]) -> Result<(), E>,
) -> Result<(), E> {
    let width = PANEL_WIDTH;
    let mut top: u16 = 0;
    while top < PANEL_HEIGHT {
        let rows = BAND_ROWS.min(PANEL_HEIGHT - top);
        let pixels = &mut band[..usize::from(width) * usize::from(rows)];
        pixels.fill(CLEAR);
        scene.draw(&mut BandRenderer::new(pixels, width, top));
        let area = Rect {
            x: 0,
            y: i32::from(top),
            width: i32::from(width),
            height: i32::from(rows),
        };
        flush(area, pixels)?;
        top += rows;
    }
    Ok(())
}
