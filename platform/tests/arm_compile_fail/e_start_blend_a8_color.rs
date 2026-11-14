// expect-error: E0133
#![no_std]
// DISCO ERRATA-004 item E: start_blend_a8_color requires unsafe
pub fn f(b: &mut rlvgl_platform::dma2d::Dma2dBlitter, p: *mut u8) {
    b.start_blend_a8_color(p, 1, 1, 0, p, 4);
}
