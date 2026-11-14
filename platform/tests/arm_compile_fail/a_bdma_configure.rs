// expect-error: E0133
#![no_std]
// DISCO ERRATA-004 item A: BdmaSai4Rx::configure requires unsafe
pub fn f(rx: &mut rlvgl_platform::bdma::BdmaSai4Rx, q: *mut u16) {
    rx.configure(0, q, q, 2);
}
