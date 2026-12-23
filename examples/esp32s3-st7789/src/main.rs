//! esp-hal wiring for the ESP32-S3 ST7789 example (PANEL-00 PANEL-02).
//!
//! On the Xtensa target this binary brings up SPI2 and the panel's control
//! pins with esp-hal 1.3, pulses the panel's hardware reset, runs the ST7789
//! software init through `St7789Display::init`, then redraws the scene from
//! `esp32s3_st7789::scene` band by band with `St7789Display::try_flush`,
//! advancing the progress bar each frame. Pins, bus settings and panel size
//! come from `esp32s3_st7789::board` and are unverified: nothing here has run
//! on hardware (INV-PANEL-11). There is no backlight control; a panel whose
//! backlight needs a GPIO stays dark until the caller drives it. There is no
//! input device (INV-PANEL-9).
//!
//! On every other target the binary is an empty stub, so the library and the
//! host test build without esp-hal.
//!
//! Provenance: the pin assignment, the 40 MHz SPI Mode 0 bus and the reset
//! pulse are adapted from the maxi-tools/rlvgl fork, crate `platform-esp32s3`
//! (example `aibi_face_demo`, written for esp-hal 0.22 and rewritten here for
//! esp-hal 1.3), by Maxi Boch (GitHub `maxiboch`), taken under its
//! `MIT OR Apache-2.0` declaration by rlvgl's MIT election (PANEL-00 §9,
//! INV-PANEL-10).
#![cfg_attr(target_arch = "xtensa", no_std)]
#![cfg_attr(target_arch = "xtensa", no_main)]
#![deny(missing_docs)]

#[cfg(target_arch = "xtensa")]
mod esp {
    extern crate alloc;

    use alloc::boxed::Box;
    use alloc::vec;

    use embedded_hal_bus::spi::ExclusiveDevice;
    use esp_backtrace as _;
    use esp_hal::delay::Delay;
    use esp_hal::gpio::{Level, Output, OutputConfig, Pin};
    use esp_hal::main;
    use esp_hal::spi::Mode;
    use esp_hal::spi::master::{Config as SpiConfig, Spi};
    use esp_hal::time::Rate;
    use esp_println::println;

    use esp32s3_st7789::board::{
        PANEL_HEIGHT, PANEL_WIDTH, PIN_CS, PIN_DC, PIN_MOSI, PIN_RST, PIN_SCLK, RESET_LOW_MS,
        RESET_RECOVERY_MS, SPI_FREQUENCY_HZ, SPI_MODE,
    };
    use esp32s3_st7789::scene::{BAND_PIXELS, BAR_MAX, CLEAR, Scene, present};
    use rlvgl_core::widget::Color;
    use rlvgl_platform::{St7789Config, St7789Display};

    esp_bootloader_esp_idf::esp_app_desc!();

    /// Heap for the widgets' strings and the band buffer: one band of
    /// `Color` is `BAND_PIXELS * 4` bytes (about 23 KB).
    const HEAP_SIZE: usize = 48 * 1024;

    /// Halt with a message; used when bring-up cannot continue.
    fn halt(what: &str) -> ! {
        println!("esp32s3-st7789: {what}; halting");
        loop {
            core::hint::spin_loop();
        }
    }

    /// Entry point: bring up SPI and the panel, then redraw the scene forever.
    #[main]
    fn main() -> ! {
        esp_alloc::heap_allocator!(size: HEAP_SIZE);
        let p = esp_hal::init(esp_hal::Config::default());

        // Board-neutral pin binding. The `PIN_*` constants are the named,
        // unverified board facts; the peripherals bound here must match them,
        // which the checks below enforce at start-up.
        let sclk = p.GPIO12;
        let mosi = p.GPIO11;
        let cs = p.GPIO10;
        let dc = p.GPIO9;
        let rst = p.GPIO8;
        if sclk.number() != PIN_SCLK
            || mosi.number() != PIN_MOSI
            || cs.number() != PIN_CS
            || dc.number() != PIN_DC
            || rst.number() != PIN_RST
        {
            halt("pin binding does not match board::PIN_* constants");
        }
        let mode = match SPI_MODE {
            0 => Mode::_0,
            1 => Mode::_1,
            2 => Mode::_2,
            _ => Mode::_3,
        };

        let spi = match Spi::new(
            p.SPI2,
            SpiConfig::default()
                .with_frequency(Rate::from_hz(SPI_FREQUENCY_HZ))
                .with_mode(mode),
        ) {
            Ok(spi) => spi.with_sck(sclk).with_mosi(mosi),
            Err(_) => halt("SPI2 configuration rejected"),
        };

        let cs = Output::new(cs, Level::High, OutputConfig::default());
        let dc = Output::new(dc, Level::Low, OutputConfig::default());
        let mut rst = Output::new(rst, Level::High, OutputConfig::default());
        let delay = Delay::new();

        // Hardware reset is the caller's (INV-PANEL-5): pulse RST low, then
        // wait before the software init sequence.
        rst.set_low();
        delay.delay_millis(RESET_LOW_MS);
        rst.set_high();
        delay.delay_millis(RESET_RECOVERY_MS);

        // CS is driven by the `ExclusiveDevice` wrapper, which turns the
        // esp-hal `SpiBus` into the `SpiDevice` the driver needs.
        let device = match ExclusiveDevice::new(spi, cs, Delay::new()) {
            Ok(device) => device,
            Err(_) => halt("chip-select setup failed"),
        };
        let mut display = match St7789Display::new(device, dc, PANEL_WIDTH, PANEL_HEIGHT) {
            Ok(display) => display,
            Err(_) => halt("St7789Display::new failed"),
        };
        if let Err(e) = display.init(St7789Config::default(), |ms| delay.delay_millis(ms)) {
            println!("esp32s3-st7789: init failed: {e:?}");
            halt("panel init failed");
        }

        // One band buffer on the heap, reused for every band of every frame.
        // Built through a `Vec` so the ~23 KB array is never on the stack.
        let mut band: Box<[Color; BAND_PIXELS]> =
            match vec![CLEAR; BAND_PIXELS].into_boxed_slice().try_into() {
                Ok(band) => band,
                Err(_) => halt("band buffer allocation has the wrong length"),
            };
        let mut scene = Scene::new(0);
        let mut progress = 0;
        loop {
            scene.set_progress(progress);
            if let Err(e) = present(&scene, &mut band, |area, pixels| {
                display.try_flush(area, pixels)
            }) {
                println!("esp32s3-st7789: flush failed: {e:?}");
            }
            progress = if progress >= BAR_MAX { 0 } else { progress + 5 };
            delay.delay_millis(100);
        }
    }
}

/// Host stub: the example only runs on the ESP32-S3 (Xtensa) target.
#[cfg(not(target_arch = "xtensa"))]
fn main() {}
