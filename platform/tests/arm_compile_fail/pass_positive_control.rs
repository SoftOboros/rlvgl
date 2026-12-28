// expect-pass
#![no_std]
// DISCO ERRATA-004 positive control: every API used correctly compiles
use rlvgl_platform::blit::PixelFmt;
use rlvgl_platform::dma2d::Dma2dBlitter;
use rlvgl_platform::dma2d_draw::Dma2dOverlayCtx;
use rlvgl_platform::mic_capture::MicCapture;
use rlvgl_platform::{bdma::BdmaSai4Rx, dma_sai::DmaSai1Tx};

pub fn all(b: &mut Dma2dBlitter, rx: &mut BdmaSai4Rx, tx: &mut DmaSai1Tx, p: *mut u8, q: *mut u16) {
    // SAFETY: fixture only; never executed.
    unsafe {
        b.fill_raw(p, 4, 1, 1, 0, PixelFmt::Argb8888);
        b.blit_raw(p, 4, p, 4, 1, 1, PixelFmt::Argb8888);
        b.start_blend_a8_color(p, 1, 1, 0, p, 4);
        b.start_blend_a8_column(p, 1, 0, p, 0);
        b.blend_a8_color(p, 1, 1, 0, p, 4);
        rx.configure(0, q, q, 2);
        tx.configure(0, p, p, 2);
        let _ = Dma2dOverlayCtx::new(p, 4, 1, 1, None);
    }
}

pub fn mic(m: &mut MicCapture, a: &'static mut [u16], b: &'static mut [u16]) {
    m.init(a, b, 64, 1, 37);
}

pub fn typed_blit<'b>(
    b: &'b mut Dma2dBlitter,
    d: rlvgl_platform::hwcore::surface::BorrowedForDma<'b, rlvgl_platform::hwcore::surface::BackBuffer<'b>>,
    p: *const u8,
) {
    // SAFETY: fixture only; never executed.
    let _ = unsafe { b.start_blit_typed(p, 4, d, (0, 0), 1, 1) };
}
