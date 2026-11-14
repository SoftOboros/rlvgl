// expect-error: E0616
#![no_std]
// DISCO ERRATA-004 item F: the raw `fb` field is private
pub fn f(c: &mut rlvgl_platform::dma2d_draw::Dma2dOverlayCtx) {
    c.fb = core::ptr::null_mut();
}
