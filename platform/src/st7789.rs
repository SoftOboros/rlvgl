//! Driver for the ST7789 LCD controller over SPI (PANEL-00 INV-PANEL-1 to 7).
//!
//! The driver frames every command byte with D/C low and every parameter and
//! pixel byte with D/C high, packs rlvgl [`Color`] values as big-endian
//! RGB565, streams pixels through a fixed 640-byte staging buffer, checks the
//! window and pixel count before any byte reaches the bus, and offers a
//! parameterized software init sequence. It depends only on the
//! `embedded-hal` 1.0 traits and `display-interface`/`display-interface-spi`
//! 0.5, so it works with any HAL that provides an [`SpiDevice`] and an
//! [`OutputPin`].
//!
//! Provenance: framing, packing, chunked flush, guards and the init sequence
//! are adapted from the maxi-tools/rlvgl fork, crate `platform-esp32s3`, by
//! Maxi Boch (GitHub `maxiboch`), taken under its `MIT OR Apache-2.0`
//! declaration by rlvgl's MIT election (PANEL-00 §9, INV-PANEL-10).
use crate::display::DisplayDriver;
use crate::screen::Screen;
use display_interface::{DataFormat, DisplayError, WriteOnlyDataCommand};
use display_interface_spi::SPIInterface;
use embedded_hal::digital::OutputPin;
use embedded_hal::spi::SpiDevice;
use rlvgl_core::widget::{Color, Rect};

/// SWRESET: software reset.
const CMD_SWRESET: u8 = 0x01;
/// SLPOUT: leave sleep mode.
const CMD_SLPOUT: u8 = 0x11;
/// NORON: normal display mode on.
const CMD_NORON: u8 = 0x13;
/// INVOFF: display inversion off.
const CMD_INVOFF: u8 = 0x20;
/// INVON: display inversion on.
const CMD_INVON: u8 = 0x21;
/// DISPON: display on.
const CMD_DISPON: u8 = 0x29;
/// CASET: column address set.
const CMD_CASET: u8 = 0x2A;
/// RASET: row address set.
const CMD_RASET: u8 = 0x2B;
/// RAMWR: memory write.
const CMD_RAMWR: u8 = 0x2C;
/// MADCTL: memory data access control.
const CMD_MADCTL: u8 = 0x36;
/// COLMOD: interface pixel format.
const CMD_COLMOD: u8 = 0x3A;
/// COLMOD parameter selecting 16-bit RGB565.
const COLMOD_RGB565: u8 = 0x55;

/// Size in bytes of the fixed pixel staging buffer (320 RGB565 pixels).
///
/// Frozen by PANEL-00 INV-PANEL-3; changing it needs a §15 amendment.
const CHUNK_BYTES: usize = 640;

/// Configuration for [`St7789Display::init`].
///
/// `Default` gives inversion on, MADCTL `0x00` and delays of 150, 120, 10
/// and 10 ms after SWRESET, SLPOUT, NORON and DISPON respectively (PANEL-00
/// INV-PANEL-5). The struct is `#[non_exhaustive]` so that later fields can
/// be added without breaking callers; build it from `Default` and set the
/// fields you need.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct St7789Config {
    /// Send INVON (`true`) or INVOFF (`false`).
    pub invert: bool,
    /// Parameter byte sent with MADCTL (0x36).
    pub madctl: u8,
    /// Delay in milliseconds requested after SWRESET.
    pub swreset_delay_ms: u32,
    /// Delay in milliseconds requested after SLPOUT.
    pub slpout_delay_ms: u32,
    /// Delay in milliseconds requested after NORON.
    pub noron_delay_ms: u32,
    /// Delay in milliseconds requested after DISPON.
    pub dispon_delay_ms: u32,
}

impl Default for St7789Config {
    fn default() -> Self {
        Self {
            invert: true,
            madctl: 0x00,
            swreset_delay_ms: 150,
            slpout_delay_ms: 120,
            noron_delay_ms: 10,
            dispon_delay_ms: 10,
        }
    }
}

/// Display driver for the ST7789 LCD controller.
pub struct St7789Display<SPI, DC> {
    interface: SPIInterface<SPI, DC>,
    width: u16,
    height: u16,
}

/// Pack a color as big-endian RGB565, ignoring alpha (INV-PANEL-2).
fn rgb565_be(color: Color) -> [u8; 2] {
    let word = ((color.0 as u16 >> 3) << 11) | ((color.1 as u16 >> 2) << 5) | (color.2 as u16 >> 3);
    word.to_be_bytes()
}

impl<SPI, DC> St7789Display<SPI, DC>
where
    SPI: SpiDevice,
    DC: OutputPin,
{
    /// Create a new driver instance. Sends no bytes.
    pub fn new(spi: SPI, dc: DC, width: u16, height: u16) -> Result<Self, DisplayError> {
        let interface = SPIInterface::new(spi, dc);
        Ok(Self {
            interface,
            width,
            height,
        })
    }

    /// Run the ST7789 software initialization sequence (INV-PANEL-5).
    ///
    /// Sends SWRESET, SLPOUT, COLMOD (RGB565), MADCTL, INVON or INVOFF,
    /// NORON and DISPON, calling `delay_ms` with the configured delays after
    /// SWRESET, SLPOUT, NORON and DISPON. Hardware reset, backlight and panel
    /// offsets are the caller's. Stops at the first interface error.
    pub fn init<F: FnMut(u32)>(
        &mut self,
        config: St7789Config,
        mut delay_ms: F,
    ) -> Result<(), DisplayError> {
        self.command(CMD_SWRESET, &[])?;
        delay_ms(config.swreset_delay_ms);
        self.command(CMD_SLPOUT, &[])?;
        delay_ms(config.slpout_delay_ms);
        self.command(CMD_COLMOD, &[COLMOD_RGB565])?;
        self.command(CMD_MADCTL, &[config.madctl])?;
        self.command(if config.invert { CMD_INVON } else { CMD_INVOFF }, &[])?;
        self.command(CMD_NORON, &[])?;
        delay_ms(config.noron_delay_ms);
        self.command(CMD_DISPON, &[])?;
        delay_ms(config.dispon_delay_ms);
        Ok(())
    }

    /// Write `area` with `colors`, reporting failures (INV-PANEL-4).
    ///
    /// Returns [`DisplayError::OutOfBoundsError`] for an empty or
    /// out-of-panel window and [`DisplayError::InvalidFormatError`] when
    /// `colors.len()` is not `width × height`; in both cases nothing is
    /// sent. Otherwise programs the window and streams the pixels in chunks
    /// of at most 640 bytes, returning the first interface error unchanged
    /// and sending nothing after it.
    pub fn try_flush(&mut self, area: Rect, colors: &[Color]) -> Result<(), DisplayError> {
        let (x0, y0, x1, y1) = self.check(area, colors)?;
        self.set_window(x0, y0, x1, y1)?;
        let mut buf = [0u8; CHUNK_BYTES];
        let mut len = 0;
        for &color in colors {
            let [hi, lo] = rgb565_be(color);
            buf[len] = hi;
            buf[len + 1] = lo;
            len += 2;
            if len == CHUNK_BYTES {
                self.interface.send_data(DataFormat::U8(&buf[..len]))?;
                len = 0;
            }
        }
        if len > 0 {
            self.interface.send_data(DataFormat::U8(&buf[..len]))?;
        }
        Ok(())
    }

    /// Check the window and pixel count without touching the bus.
    ///
    /// Returns the inclusive window corners `(x0, y0, x1, y1)`. All
    /// arithmetic is widened to `i64`/`u64`, so no `i32` input can overflow.
    fn check(&self, area: Rect, colors: &[Color]) -> Result<(u16, u16, u16, u16), DisplayError> {
        let (x, y) = (i64::from(area.x), i64::from(area.y));
        let (w, h) = (i64::from(area.width), i64::from(area.height));
        if w <= 0
            || h <= 0
            || x < 0
            || y < 0
            || x + w > i64::from(self.width)
            || y + h > i64::from(self.height)
        {
            return Err(DisplayError::OutOfBoundsError);
        }
        // Both factors are in 1..=u16::MAX here, so the product fits in u64.
        if colors.len() as u64 != (w as u64) * (h as u64) {
            return Err(DisplayError::InvalidFormatError);
        }
        // Every value below is in 0..u16::MAX after the bounds check.
        Ok((x as u16, y as u16, (x + w - 1) as u16, (y + h - 1) as u16))
    }

    /// Send one command byte (D/C low) and its parameter bytes (D/C high).
    fn command(&mut self, cmd: u8, params: &[u8]) -> Result<(), DisplayError> {
        self.interface.send_commands(DataFormat::U8(&[cmd]))?;
        if !params.is_empty() {
            self.interface.send_data(DataFormat::U8(params))?;
        }
        Ok(())
    }

    /// Program the address window and open the pixel stream (INV-PANEL-1).
    fn set_window(&mut self, x0: u16, y0: u16, x1: u16, y1: u16) -> Result<(), DisplayError> {
        let [x0h, x0l] = x0.to_be_bytes();
        let [x1h, x1l] = x1.to_be_bytes();
        let [y0h, y0l] = y0.to_be_bytes();
        let [y1h, y1l] = y1.to_be_bytes();
        self.command(CMD_CASET, &[x0h, x0l, x1h, x1l])?;
        self.command(CMD_RASET, &[y0h, y0l, y1h, y1l])?;
        self.command(CMD_RAMWR, &[])
    }
}

impl<SPI, DC> DisplayDriver for St7789Display<SPI, DC>
where
    SPI: SpiDevice,
    DC: OutputPin,
{
    fn screen(&self) -> Screen {
        Screen::landscape(self.width as u32, self.height as u32)
    }
    /// Write a pixel buffer to the display at the given rectangle.
    ///
    /// Calls [`St7789Display::try_flush`] and discards its result; use
    /// `try_flush` to observe guard and transport errors.
    fn flush(&mut self, area: Rect, colors: &[Color]) {
        let _ = self.try_flush(area, colors);
    }
}
