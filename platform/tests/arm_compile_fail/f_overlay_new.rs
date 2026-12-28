// expect-error: E0133
#![no_std]
// DISCO ERRATA-004 item F: Dma2dOverlayCtx::new requires unsafe
pub fn f(p: *mut u8) -> rlvgl_platform::dma2d_draw::Dma2dOverlayCtx {
    rlvgl_platform::dma2d_draw::Dma2dOverlayCtx::new(p, 4, 1, 1, None)
}
