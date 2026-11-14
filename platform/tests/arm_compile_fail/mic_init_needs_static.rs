// expect-error: E0597
#![no_std]
// DISCO ERRATA-004 EOQ-004: MicCapture::init needs 'static banks
pub fn f(m: &mut rlvgl_platform::mic_capture::MicCapture) {
    let mut a = [0u16; 4];
    let mut b = [0u16; 4];
    m.init(&mut a, &mut b, 64, 1, 37);
}
