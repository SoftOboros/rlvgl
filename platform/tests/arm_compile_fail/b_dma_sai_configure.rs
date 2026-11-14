// expect-error: E0133
#![no_std]
// DISCO ERRATA-004 item B: DmaSai1Tx::configure requires unsafe
pub fn f(tx: &mut rlvgl_platform::dma_sai::DmaSai1Tx, p: *const u8) {
    tx.configure(0, p, p, 2);
}
