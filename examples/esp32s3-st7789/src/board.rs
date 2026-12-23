//! Board facts for the ESP32-S3 ST7789 example: panel geometry, SPI bus
//! settings, pins and reset timing.
//!
//! Every value here is **unverified**: no board has been identified and
//! nothing has been run on hardware (PANEL-00 INV-PANEL-8, INV-PANEL-11). The
//! example is board-neutral; before any bench round (`GATE-011`) these values
//! are to be replaced with those of the Waveshare ESP32-S3-LCD-1.54, taken
//! from that board's own documentation.
//!
//! Provenance: the pin assignment, the 40 MHz SPI Mode 0 bus settings, the
//! 240x240 panel size and the reset timing are adapted from the maxi-tools/rlvgl
//! fork, crate `platform-esp32s3` (example `aibi_face_demo`), by Maxi Boch
//! (GitHub `maxiboch`), taken under its `MIT OR Apache-2.0` declaration by
//! rlvgl's MIT election (PANEL-00 §9, INV-PANEL-10).

/// Panel width in pixels. Unverified (fork value).
pub const PANEL_WIDTH: u16 = 240;
/// Panel height in pixels. Unverified (fork value).
pub const PANEL_HEIGHT: u16 = 240;

/// SPI clock frequency in hertz. Unverified (fork value: 40 MHz).
pub const SPI_FREQUENCY_HZ: u32 = 40_000_000;
/// SPI mode number: 0 means CPOL 0, CPHA 0. Unverified (fork value).
pub const SPI_MODE: u8 = 0;

/// GPIO number of the SPI clock (SCLK). Unverified (fork value).
pub const PIN_SCLK: u8 = 12;
/// GPIO number of the SPI data output (MOSI). Unverified (fork value).
pub const PIN_MOSI: u8 = 11;
/// GPIO number of the panel chip select (CS), active low. Unverified (fork value).
pub const PIN_CS: u8 = 10;
/// GPIO number of the data/command select line (D/C). Unverified (fork value).
pub const PIN_DC: u8 = 9;
/// GPIO number of the panel hardware reset line (RST), active low. Unverified (fork value).
pub const PIN_RST: u8 = 8;

/// Time the reset line is held low, in milliseconds. Unverified (fork value).
pub const RESET_LOW_MS: u32 = 10;
/// Time waited after releasing reset before the init sequence, in
/// milliseconds. Unverified (fork value).
pub const RESET_RECOVERY_MS: u32 = 120;
