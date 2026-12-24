// expect-error: E0133
#![no_std]
// DISCO ERRATA-004 item I (DCB-00i): start_blit_typed requires unsafe
use rlvgl_platform::dma2d::Dma2dBlitter;
use rlvgl_platform::hwcore::surface::{BackBuffer, BorrowedForDma};
pub fn f<'b>(b: &'b mut Dma2dBlitter, d: BorrowedForDma<'b, BackBuffer<'b>>, p: *const u8) {
    let _ = b.start_blit_typed(p, 4, d, (0, 0), 1, 1);
}
