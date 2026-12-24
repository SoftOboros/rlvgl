// expect-error: E0133
#![no_std]
// DISCO ERRATA-004 item E: start_blend_a8_column requires unsafe
pub fn f(b: &mut rlvgl_platform::dma2d::Dma2dBlitter, p: *mut u8) {
    b.start_blend_a8_column(p, 1, 0, p, 0);
}
