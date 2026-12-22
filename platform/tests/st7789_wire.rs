//! Host wire test for the ST7789 driver (PANEL-00 GATE-006).
//!
//! Drives `St7789Display` through hand-written mock `SpiDevice` and D/C
//! `OutputPin` types and records every SPI transaction with the D/C level it
//! was sent under, interleaved with init delay requests. It asserts the
//! command/parameter framing (INV-PANEL-1), the RGB565 reference vectors
//! (INV-PANEL-2), the chunked transaction count and stop-on-first-error
//! (INV-PANEL-3), the guards (INV-PANEL-4) and the init stream
//! (INV-PANEL-5).
//!
//! One "transaction" is one call to `SpiDevice::transaction`.
//! `display-interface-spi` 0.5 maps each `send_commands` or `send_data` call
//! with `DataFormat::U8` onto exactly one `SpiDevice::write`, which is one
//! transaction holding one write, with D/C driven low or high just before.
//!
//! This is evidence of byte framing only, not of anything on glass
//! (INV-PANEL-11). The file compiles to nothing without feature `st7789`.
#![cfg(feature = "st7789")]

use std::cell::RefCell;
use std::convert::Infallible;
use std::rc::Rc;

use display_interface::DisplayError;
use embedded_hal::digital::{ErrorType as PinErrorType, OutputPin};
use embedded_hal::spi::{ErrorKind, ErrorType as SpiErrorType, Operation, SpiDevice};
use rlvgl_core::widget::{Color, Rect};
use rlvgl_platform::display::DisplayDriver;
use rlvgl_platform::{St7789Config, St7789Display};

/// Level of the D/C line when a transaction was sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dc {
    /// Never driven since the mock was created.
    Undriven,
    /// Low: command bytes.
    Cmd,
    /// High: parameter and pixel bytes.
    Data,
}

/// One recorded bus or delay event.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ev {
    /// A completed SPI transaction and the D/C level it was sent under.
    Tx(Dc, Vec<u8>),
    /// A transaction the mock failed on purpose; its bytes did not land.
    Failed(Dc, Vec<u8>),
    /// A delay requested by `init`, in milliseconds.
    Delay(u32),
}

/// Shared state of the mock bus.
struct Bus {
    dc: Dc,
    events: Vec<Ev>,
    /// Zero-based transaction index the SPI mock fails on, if any.
    fail_at: Option<usize>,
    transactions: usize,
}

type Shared = Rc<RefCell<Bus>>;

/// Mock D/C pin that records its level in the shared bus state.
struct MockDc(Shared);

impl PinErrorType for MockDc {
    type Error = Infallible;
}

impl OutputPin for MockDc {
    fn set_low(&mut self) -> Result<(), Infallible> {
        self.0.borrow_mut().dc = Dc::Cmd;
        Ok(())
    }
    fn set_high(&mut self) -> Result<(), Infallible> {
        self.0.borrow_mut().dc = Dc::Data;
        Ok(())
    }
}

/// Mock SPI device that records each transaction's bytes and D/C level.
struct MockSpi(Shared);

impl SpiErrorType for MockSpi {
    type Error = ErrorKind;
}

impl SpiDevice for MockSpi {
    fn transaction(&mut self, ops: &mut [Operation<'_, u8>]) -> Result<(), ErrorKind> {
        let mut bus = self.0.borrow_mut();
        let mut bytes = Vec::new();
        assert_eq!(
            ops.len(),
            1,
            "expected exactly one operation per transaction"
        );
        for op in ops.iter() {
            match op {
                Operation::Write(w) => bytes.extend_from_slice(w),
                other => panic!("unexpected SPI operation: {other:?}"),
            }
        }
        let index = bus.transactions;
        bus.transactions += 1;
        let dc = bus.dc;
        if bus.fail_at == Some(index) {
            bus.events.push(Ev::Failed(dc, bytes));
            return Err(ErrorKind::Other);
        }
        bus.events.push(Ev::Tx(dc, bytes));
        Ok(())
    }
}

/// Panel width used by most tests (above 255 so high address bytes matter).
const W: u16 = 320;
/// Panel height used by most tests.
const H: u16 = 240;

fn bus(fail_at: Option<usize>) -> Shared {
    Rc::new(RefCell::new(Bus {
        dc: Dc::Undriven,
        events: Vec::new(),
        fail_at,
        transactions: 0,
    }))
}

fn display(bus: &Shared, width: u16, height: u16) -> St7789Display<MockSpi, MockDc> {
    St7789Display::new(MockSpi(bus.clone()), MockDc(bus.clone()), width, height)
        .expect("new must not fail")
}

fn events(bus: &Shared) -> Vec<Ev> {
    bus.borrow().events.clone()
}

fn cmd(bytes: &[u8]) -> Ev {
    Ev::Tx(Dc::Cmd, bytes.to_vec())
}

fn data(bytes: &[u8]) -> Ev {
    Ev::Tx(Dc::Data, bytes.to_vec())
}

fn rect(x: i32, y: i32, width: i32, height: i32) -> Rect {
    Rect {
        x,
        y,
        width,
        height,
    }
}

/// The five window-programming transactions INV-PANEL-1 requires.
fn window(x0: u16, y0: u16, x1: u16, y1: u16) -> Vec<Ev> {
    let [x0h, x0l] = x0.to_be_bytes();
    let [x1h, x1l] = x1.to_be_bytes();
    let [y0h, y0l] = y0.to_be_bytes();
    let [y1h, y1l] = y1.to_be_bytes();
    vec![
        cmd(&[0x2A]),
        data(&[x0h, x0l, x1h, x1l]),
        cmd(&[0x2B]),
        data(&[y0h, y0l, y1h, y1l]),
        cmd(&[0x2C]),
    ]
}

/// Deterministic, varied pixel colors.
fn pattern(n: usize) -> Vec<Color> {
    (0..n)
        .map(|i| {
            let i = i as u32;
            Color(
                (i * 37) as u8,
                (i * 91 + 13) as u8,
                (i * 53 + 7) as u8,
                (i * 11) as u8,
            )
        })
        .collect()
}

/// Render a driver result for comparison; `DisplayError` has no `PartialEq`.
fn outcome(result: Result<(), DisplayError>) -> String {
    format!("{result:?}")
}

/// Reference RGB565 big-endian packing, written independently of the driver.
fn reference_bytes(colors: &[Color]) -> Vec<u8> {
    let mut out = Vec::with_capacity(colors.len() * 2);
    for c in colors {
        let r5 = u16::from(c.0) >> 3;
        let g6 = u16::from(c.1) >> 2;
        let b5 = u16::from(c.2) >> 3;
        let word = r5 * 2048 + g6 * 32 + b5;
        out.push((word / 256) as u8);
        out.push((word % 256) as u8);
    }
    out
}

#[test]
fn new_sends_no_bytes() {
    let b = bus(None);
    let _d = display(&b, W, H);
    assert!(events(&b).is_empty(), "new() must not touch the bus");
}

#[test]
fn window_framing_matches_inv_panel_1() {
    let b = bus(None);
    let mut d = display(&b, W, H);
    let px = [Color(0, 255, 0, 255), Color(0, 28, 0, 255)];
    d.try_flush(rect(300, 200, 2, 1), &px).expect("valid flush");
    let mut expected = window(300, 200, 301, 200);
    expected.push(data(&[0x07, 0xE0, 0x00, 0xE0]));
    assert_eq!(events(&b), expected);
    // Spot-check the high address bytes explicitly.
    assert_eq!(events(&b)[1], data(&[0x01, 0x2C, 0x01, 0x2D]));
    assert_eq!(events(&b)[3], data(&[0x00, 0xC8, 0x00, 0xC8]));
}

#[test]
fn rgb565_reference_vectors_inv_panel_2() {
    let vectors: [((u8, u8, u8), [u8; 2]); 5] = [
        ((0, 255, 0), [0x07, 0xE0]),
        ((0, 28, 0), [0x00, 0xE0]),
        ((255, 255, 255), [0xFF, 0xFF]),
        ((255, 0, 0), [0xF8, 0x00]),
        ((0, 0, 255), [0x00, 0x1F]),
    ];
    for ((r, g, b), want) in vectors {
        for alpha in [0u8, 128, 255] {
            let bus = bus(None);
            let mut d = display(&bus, W, H);
            d.try_flush(rect(0, 0, 1, 1), &[Color(r, g, b, alpha)])
                .expect("valid flush");
            let ev = events(&bus);
            assert_eq!(ev.len(), 6, "window plus one data transaction");
            assert_eq!(
                ev[5],
                data(&want),
                "Color({r}, {g}, {b}, {alpha}) must pack to {want:02X?}"
            );
        }
    }
}

#[test]
fn chunked_transaction_count_inv_panel_3() {
    // (width, height): pixel counts 1, 319, 320, 322, 640, 900, 960.
    let sizes = [
        (1, 1),
        (319, 1),
        (320, 1),
        (7, 46),
        (320, 2),
        (300, 3),
        (320, 3),
    ];
    for (w, h) in sizes {
        let n = (w * h) as usize;
        let colors = pattern(n);
        let b = bus(None);
        let mut d = display(&b, W, H);
        d.try_flush(rect(0, 0, w, h), &colors).expect("valid flush");
        let ev = events(&b);
        assert_eq!(&ev[..5], &window(0, 0, (w - 1) as u16, (h - 1) as u16)[..]);
        let chunks: Vec<Vec<u8>> = ev[5..]
            .iter()
            .map(|e| match e {
                Ev::Tx(Dc::Data, bytes) => bytes.clone(),
                other => panic!("non-data event after RAMWR: {other:?}"),
            })
            .collect();
        let want_chunks = (2 * n).div_ceil(640);
        assert_eq!(
            chunks.len(),
            want_chunks,
            "{n} px must use {want_chunks} data transactions"
        );
        for (i, c) in chunks.iter().enumerate() {
            if i + 1 < chunks.len() {
                assert_eq!(c.len(), 640, "every chunk but the last is full");
            }
            assert!(!c.is_empty() && c.len() <= 640);
        }
        assert_eq!(chunks.concat(), reference_bytes(&colors), "{n} px payload");
    }
}

#[test]
fn stops_at_first_error_inv_panel_3() {
    // 960 px: five window transactions, then data chunks at indices 5, 6, 7.
    let colors = pattern(960);
    for fail_at in [1usize, 4, 5, 6, 7] {
        let b = bus(Some(fail_at));
        let mut d = display(&b, W, H);
        let result = d.try_flush(rect(0, 0, 320, 3), &colors);
        assert_eq!(
            outcome(result),
            "Err(BusWriteError)",
            "failure at transaction {fail_at} must be reported"
        );
        let ev = events(&b);
        assert_eq!(
            ev.len(),
            fail_at + 1,
            "nothing may be sent after the failing transaction {fail_at}"
        );
        assert!(matches!(ev.last(), Some(Ev::Failed(..))));
        assert_eq!(b.borrow().transactions, fail_at + 1);
    }
}

#[test]
fn guards_reject_before_the_bus_inv_panel_4() {
    let out_of_bounds = [
        rect(0, 0, 0, 1),
        rect(0, 0, 1, 0),
        rect(0, 0, -1, 1),
        rect(0, 0, 1, -1),
        rect(-1, 0, 1, 1),
        rect(0, -1, 1, 1),
        rect(320, 0, 1, 1),
        rect(0, 240, 1, 1),
        rect(319, 0, 2, 1),
        rect(0, 239, 1, 2),
        rect(0, 0, 321, 1),
        rect(0, 0, 1, 241),
        rect(i32::MIN, 0, 1, 1),
        rect(0, i32::MIN, 1, 1),
        rect(i32::MAX, 0, 1, 1),
        rect(0, i32::MAX, 1, 1),
        rect(0, 0, i32::MAX, 1),
        rect(0, 0, 1, i32::MAX),
        rect(0, 0, i32::MIN, 1),
        rect(0, 0, 1, i32::MIN),
        rect(1, 0, i32::MAX, 1),
        rect(0, 1, 1, i32::MAX),
        rect(i32::MAX, i32::MAX, i32::MAX, i32::MAX),
        rect(i32::MIN, i32::MIN, i32::MIN, i32::MIN),
        rect(i32::MAX, 0, i32::MAX, 1),
        rect(-5, 0, 10, 1),
    ];
    for area in out_of_bounds {
        let b = bus(None);
        let mut d = display(&b, W, H);
        assert_eq!(
            outcome(d.try_flush(area, &[Color(1, 2, 3, 4)])),
            "Err(OutOfBoundsError)",
            "{area:?} must be rejected as out of bounds"
        );
        assert!(events(&b).is_empty(), "{area:?}: no byte may reach the bus");
    }

    let mismatched: [(Rect, usize); 6] = [
        (rect(0, 0, 2, 2), 3),
        (rect(0, 0, 2, 2), 5),
        (rect(0, 0, 2, 2), 0),
        (rect(0, 0, 1, 1), 2),
        (rect(0, 0, 320, 240), 320 * 240 - 1),
        (rect(10, 10, 3, 1), 6),
    ];
    for (area, len) in mismatched {
        let b = bus(None);
        let mut d = display(&b, W, H);
        assert_eq!(
            outcome(d.try_flush(area, &pattern(len))),
            "Err(InvalidFormatError)",
            "{area:?} with {len} colors must be rejected as a count mismatch"
        );
        assert!(
            events(&b).is_empty(),
            "{area:?}/{len}: no byte may reach the bus"
        );
    }

    // A zero-sized panel rejects everything.
    let b = bus(None);
    let mut d = display(&b, 0, 0);
    assert_eq!(
        outcome(d.try_flush(rect(0, 0, 1, 1), &[Color(0, 0, 0, 0)])),
        "Err(OutOfBoundsError)"
    );
    assert!(events(&b).is_empty());

    // Windows touching the far edges are accepted.
    for (area, x1, y1) in [
        (rect(319, 239, 1, 1), 319, 239),
        (rect(0, 0, 320, 240), 319, 239),
    ] {
        let n = (area.width * area.height) as usize;
        let b = bus(None);
        let mut d = display(&b, W, H);
        d.try_flush(area, &pattern(n))
            .expect("edge window is valid");
        assert_eq!(
            &events(&b)[..5],
            &window(area.x as u16, area.y as u16, x1, y1)[..]
        );
    }
}

#[test]
fn flush_and_try_flush_send_identical_bytes_inv_panel_4() {
    let cases: Vec<(Rect, Vec<Color>, Option<usize>)> = vec![
        (rect(300, 200, 2, 1), pattern(2), None),
        (rect(0, 0, 320, 3), pattern(960), None),
        (rect(0, 0, 320, 3), pattern(960), Some(6)),
        (rect(0, 0, 7, 46), pattern(322), Some(2)),
        (rect(319, 0, 2, 1), pattern(2), None),
        (
            rect(i32::MAX, i32::MAX, i32::MAX, i32::MAX),
            pattern(1),
            None,
        ),
        (rect(0, 0, 2, 2), pattern(3), None),
    ];
    for (area, colors, fail_at) in cases {
        let b1 = bus(fail_at);
        let mut d1 = display(&b1, W, H);
        let _ = d1.try_flush(area, &colors);
        let b2 = bus(fail_at);
        let mut d2 = display(&b2, W, H);
        d2.flush(area, &colors);
        assert_eq!(events(&b1), events(&b2), "{area:?} fail_at={fail_at:?}");
    }
}

#[test]
fn screen_is_landscape_panel_size() {
    let b = bus(None);
    let d = display(&b, W, H);
    assert_eq!(
        d.screen(),
        rlvgl_platform::screen::Screen::landscape(320, 240)
    );
    assert!(events(&b).is_empty());
}

#[test]
fn config_default_matches_inv_panel_5() {
    let c = St7789Config::default();
    assert!(c.invert);
    assert_eq!(c.madctl, 0x00);
    assert_eq!(c.swreset_delay_ms, 150);
    assert_eq!(c.slpout_delay_ms, 120);
    assert_eq!(c.noron_delay_ms, 10);
    assert_eq!(c.dispon_delay_ms, 10);
}

fn run_init(config: St7789Config) -> Vec<Ev> {
    let b = bus(None);
    let mut d = display(&b, W, H);
    let delays = b.clone();
    d.init(config, |ms| delays.borrow_mut().events.push(Ev::Delay(ms)))
        .expect("init on a working bus");
    events(&b)
}

#[test]
fn init_default_stream_inv_panel_5() {
    let expected = vec![
        cmd(&[0x01]),
        Ev::Delay(150),
        cmd(&[0x11]),
        Ev::Delay(120),
        cmd(&[0x3A]),
        data(&[0x55]),
        cmd(&[0x36]),
        data(&[0x00]),
        cmd(&[0x21]),
        cmd(&[0x13]),
        Ev::Delay(10),
        cmd(&[0x29]),
        Ev::Delay(10),
    ];
    assert_eq!(run_init(St7789Config::default()), expected);
}

#[test]
fn init_custom_stream_inv_panel_5() {
    let mut config = St7789Config::default();
    config.invert = false;
    config.madctl = 0x60;
    config.swreset_delay_ms = 5;
    config.slpout_delay_ms = 6;
    config.noron_delay_ms = 7;
    config.dispon_delay_ms = 8;
    let expected = vec![
        cmd(&[0x01]),
        Ev::Delay(5),
        cmd(&[0x11]),
        Ev::Delay(6),
        cmd(&[0x3A]),
        data(&[0x55]),
        cmd(&[0x36]),
        data(&[0x60]),
        cmd(&[0x20]),
        cmd(&[0x13]),
        Ev::Delay(7),
        cmd(&[0x29]),
        Ev::Delay(8),
    ];
    assert_eq!(run_init(config), expected);
}

#[test]
fn init_stops_at_first_error() {
    // Fail on COLMOD's parameter (transaction index 3).
    let b = bus(Some(3));
    let mut d = display(&b, W, H);
    let delays = b.clone();
    let result = d.init(St7789Config::default(), |ms| {
        delays.borrow_mut().events.push(Ev::Delay(ms))
    });
    assert_eq!(outcome(result), "Err(BusWriteError)");
    let ev = events(&b);
    assert_eq!(
        ev,
        vec![
            cmd(&[0x01]),
            Ev::Delay(150),
            cmd(&[0x11]),
            Ev::Delay(120),
            cmd(&[0x3A]),
            Ev::Failed(Dc::Data, vec![0x55]),
        ]
    );
}
