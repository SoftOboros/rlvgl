// expect-error: E0133
#![no_std]
// DISCO ERRATA-004 item C: Dma2dBlitter::fill_raw requires unsafe
use rlvgl_platform::blit::PixelFmt;
pub fn f(b: &mut rlvgl_platform::dma2d::Dma2dBlitter, p: *mut u8) {
    b.fill_raw(p, 4, 1, 1, 0, PixelFmt::Argb8888);
}
