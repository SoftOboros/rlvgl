//! HAL-free half of the ESP32-S3 ST7789 example (PANEL-00 PANEL-02).
//!
//! [`board`] names the board facts the wiring uses: panel size, SPI bus
//! settings and pins, all unverified on hardware. [`scene`] builds an rlvgl
//! widget scene and renders it in horizontal bands, handing each band to a
//! flush callback. Neither module depends on esp-hal, so both build for the
//! host, where `tests/scene_wire.rs` flushes the scene through
//! `rlvgl_platform::St7789Display` over a mock bus (GATE-018). The esp-hal
//! wiring lives in `src/main.rs` and builds only for the Xtensa target.
#![no_std]
#![deny(missing_docs)]

extern crate alloc;

pub mod board;
pub mod scene;
