//! Host test of the example's scene on the wire (PANEL-00 GATE-018).
//!
//! Renders `esp32s3_st7789::scene::Scene` through rlvgl's widgets and the
//! example's banded renderer, flushes every band through
//! `rlvgl_platform::St7789Display::try_flush` over hand-written mock
//! `SpiDevice` and D/C `OutputPin` types (adapted from
//! `platform/tests/st7789_wire.rs`), and checks the recorded bus traffic:
//!
//! - each band is one window: CASET 0..=width-1, RASET over the band's rows,
//!   then RAMWR, with command bytes under D/C low and parameter and pixel
//!   bytes under D/C high (INV-PANEL-1);
//! - the bands tile the 240x240 panel exactly once, top to bottom, and carry
//!   width × height × 2 pixel bytes in all;
//! - the decoded frame shows the scene's widgets: background everywhere the
//!   widgets leave it, the two LED "eyes", label text, and the bar's
//!   indicator and track.
//!
//! This is host byte evidence only (INV-PANEL-11): it says nothing about a
//! panel, colors on glass or throughput.

use std::cell::RefCell;
use std::convert::Infallible;
use std::rc::Rc;

use embedded_hal::digital::{ErrorType as PinErrorType, OutputPin};
use embedded_hal::spi::{ErrorKind, ErrorType as SpiErrorType, Operation, SpiDevice};
use esp32s3_st7789::board::{PANEL_HEIGHT, PANEL_WIDTH};
use esp32s3_st7789::scene::{
    BACKGROUND, BAND_PIXELS, BAND_ROWS, BAR, CLEAR, EYE, INDICATOR, LABEL, LEFT_EYE, RIGHT_EYE,
    Scene, TEXT, TRACK, present,
};
use rlvgl_core::widget::Color;
use rlvgl_platform::St7789Display;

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

/// One recorded SPI transaction.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ev {
    /// A completed transaction and the D/C level it was sent under.
    Tx(Dc, Vec<u8>),
    /// A transaction the mock failed on purpose; its bytes did not land.
    Failed(Dc, Vec<u8>),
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
        assert_eq!(ops.len(), 1, "expected one operation per transaction");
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

const W: usize = PANEL_WIDTH as usize;
const H: usize = PANEL_HEIGHT as usize;

fn bus(fail_at: Option<usize>) -> Shared {
    Rc::new(RefCell::new(Bus {
        dc: Dc::Undriven,
        events: Vec::new(),
        fail_at,
        transactions: 0,
    }))
}

/// Present `scene` once through `St7789Display` on a fresh mock bus.
fn run(scene: &Scene, fail_at: Option<usize>) -> (Shared, Result<(), String>) {
    let b = bus(fail_at);
    let mut display = St7789Display::new(
        MockSpi(b.clone()),
        MockDc(b.clone()),
        PANEL_WIDTH,
        PANEL_HEIGHT,
    )
    .expect("new must not fail");
    let mut band = Box::new([CLEAR; BAND_PIXELS]);
    let result = present(scene, &mut band, |area, pixels| {
        display.try_flush(area, pixels)
    })
    .map_err(|e| format!("{e:?}"));
    (b, result)
}

/// One flushed window parsed from the bus: its column and row ranges
/// (inclusive) and the pixel bytes that followed RAMWR.
#[derive(Debug)]
struct Window {
    cols: (u16, u16),
    rows: (u16, u16),
    pixels: Vec<u8>,
}

/// Parse the recorded traffic into windows, asserting INV-PANEL-1 framing:
/// CASET (D/C low) + 4 parameter bytes (D/C high), RASET (D/C low) + 4
/// parameter bytes (D/C high), RAMWR (D/C low), then pixel data (D/C high)
/// until the next command.
fn windows(events: &[Ev]) -> Vec<Window> {
    let mut out = Vec::new();
    let mut i = 0;
    let tx = |i: usize| match events.get(i) {
        Some(Ev::Tx(dc, bytes)) => (*dc, bytes.clone()),
        other => panic!("event {i}: expected a completed transaction, got {other:?}"),
    };
    let range = |bytes: &[u8]| -> (u16, u16) {
        assert_eq!(bytes.len(), 4, "address parameters are four bytes");
        (
            u16::from_be_bytes([bytes[0], bytes[1]]),
            u16::from_be_bytes([bytes[2], bytes[3]]),
        )
    };
    while i < events.len() {
        assert_eq!(tx(i), (Dc::Cmd, vec![0x2A]), "event {i}: CASET");
        let (dc, cols) = tx(i + 1);
        assert_eq!(
            dc,
            Dc::Data,
            "event {}: CASET parameters under D/C high",
            i + 1
        );
        assert_eq!(tx(i + 2), (Dc::Cmd, vec![0x2B]), "event {}: RASET", i + 2);
        let (dc, rows) = tx(i + 3);
        assert_eq!(
            dc,
            Dc::Data,
            "event {}: RASET parameters under D/C high",
            i + 3
        );
        assert_eq!(tx(i + 4), (Dc::Cmd, vec![0x2C]), "event {}: RAMWR", i + 4);
        i += 5;
        let mut pixels = Vec::new();
        while let Some(Ev::Tx(Dc::Data, bytes)) = events.get(i) {
            pixels.extend_from_slice(bytes);
            i += 1;
        }
        out.push(Window {
            cols: range(&cols),
            rows: range(&rows),
            pixels,
        });
    }
    out
}

/// Big-endian RGB565 word for `c`, computed independently of the driver.
fn rgb565(c: Color) -> u16 {
    (u16::from(c.0) >> 3) * 2048 + (u16::from(c.1) >> 2) * 32 + (u16::from(c.2) >> 3)
}

/// Rebuild the full RGB565 frame from the windows, asserting that every
/// panel pixel is written exactly once.
fn frame(windows: &[Window]) -> Vec<u16> {
    let mut frame = vec![0u16; W * H];
    let mut written = vec![0u8; W * H];
    for w in windows {
        let (pairs, rest) = w.pixels.as_chunks::<2>();
        assert!(rest.is_empty(), "pixel bytes come in pairs");
        let mut words = pairs.iter().map(|&p| u16::from_be_bytes(p));
        for y in w.rows.0..=w.rows.1 {
            for x in w.cols.0..=w.cols.1 {
                let idx = usize::from(y) * W + usize::from(x);
                frame[idx] = words.next().expect("window has a pixel for every cell");
                written[idx] += 1;
            }
        }
        assert!(
            words.next().is_none(),
            "window carries no extra pixel bytes"
        );
    }
    assert!(
        written.iter().all(|&n| n == 1),
        "every panel pixel is written exactly once"
    );
    frame
}

fn at(frame: &[u16], x: i32, y: i32) -> u16 {
    frame[y as usize * W + x as usize]
}

#[test]
fn bands_are_framed_and_tile_the_panel_once() {
    let (b, result) = run(&Scene::new(60), None);
    assert_eq!(result, Ok(()));
    let events = b.borrow().events.clone();
    assert!(
        events
            .iter()
            .all(|e| matches!(e, Ev::Tx(dc, _) if *dc != Dc::Undriven)),
        "every transaction completed with D/C driven"
    );
    let ws = windows(&events);

    let rows = usize::from(BAND_ROWS);
    assert_eq!(ws.len(), H.div_ceil(rows), "one window per band");
    let mut next_row = 0u16;
    for (n, w) in ws.iter().enumerate() {
        assert_eq!(w.cols, (0, PANEL_WIDTH - 1), "band {n}: CASET 0..=width-1");
        assert_eq!(w.rows.0, next_row, "band {n}: starts where the last ended");
        assert!(
            w.rows.1 >= w.rows.0 && w.rows.1 < PANEL_HEIGHT,
            "band {n}: rows in panel"
        );
        let band_rows = usize::from(w.rows.1 - w.rows.0) + 1;
        assert_eq!(
            w.pixels.len(),
            W * band_rows * 2,
            "band {n}: pixel byte count"
        );
        next_row = w.rows.1 + 1;
    }
    assert_eq!(next_row, PANEL_HEIGHT, "bands end at the last panel row");

    let total: usize = ws.iter().map(|w| w.pixels.len()).sum();
    assert_eq!(total, W * H * 2, "width × height × 2 pixel bytes in all");
    frame(&ws);
}

#[test]
fn frame_shows_the_scene_widgets() {
    let (b, result) = run(&Scene::new(60), None);
    assert_eq!(result, Ok(()));
    let f = frame(&windows(&b.borrow().events));

    // Nothing is left at the clear color: the background container drew
    // every pixel the other widgets did not.
    assert!(
        f.iter().all(|&p| p != rgb565(CLEAR)),
        "no pixel keeps the band clear color"
    );
    assert_eq!(at(&f, 0, 0), rgb565(BACKGROUND), "top-left is background");
    assert_eq!(
        at(&f, 239, 239),
        rgb565(BACKGROUND),
        "bottom-right is background"
    );

    // LED eyes: their centers are lit with the eye color.
    for eye in [LEFT_EYE, RIGHT_EYE] {
        let (cx, cy) = (eye.x + eye.width / 2, eye.y + eye.height / 2);
        assert_eq!(at(&f, cx, cy), rgb565(EYE), "eye center at ({cx}, {cy})");
    }

    // Label: its text drew glyph pixels in the text color, and the rest of
    // the label box is background.
    let mut text_px = 0;
    let mut bg_px = 0;
    for y in LABEL.y..LABEL.y + LABEL.height {
        for x in LABEL.x..LABEL.x + LABEL.width {
            match at(&f, x, y) {
                p if p == rgb565(TEXT) => text_px += 1,
                p if p == rgb565(BACKGROUND) => bg_px += 1,
                _ => {}
            }
        }
    }
    assert!(text_px >= 20, "label drew glyphs ({text_px} text pixels)");
    assert!(bg_px > text_px, "label box is mostly background");

    // Bar at 60 of 100: indicator near its left end, track near its right.
    let mid_y = BAR.y + BAR.height / 2;
    assert_eq!(at(&f, BAR.x + 2, mid_y), rgb565(INDICATOR), "bar indicator");
    assert_eq!(
        at(&f, BAR.x + BAR.width - 3, mid_y),
        rgb565(TRACK),
        "bar track beyond the value"
    );
}

#[test]
fn bar_progress_changes_only_the_bar() {
    let (b0, r0) = run(&Scene::new(0), None);
    let (b1, r1) = run(&Scene::new(100), None);
    assert_eq!((r0, r1), (Ok(()), Ok(())));
    let f0 = frame(&windows(&b0.borrow().events));
    let f1 = frame(&windows(&b1.borrow().events));
    let mut changed = 0;
    for y in 0..H as i32 {
        for x in 0..W as i32 {
            if at(&f0, x, y) != at(&f1, x, y) {
                changed += 1;
                let inside = (BAR.x..BAR.x + BAR.width).contains(&x)
                    && (BAR.y..BAR.y + BAR.height).contains(&y);
                assert!(inside, "pixel ({x}, {y}) outside the bar changed");
            }
        }
    }
    assert!(changed > 0, "moving the bar changes some pixels");
}

#[test]
fn bus_error_stops_the_frame() {
    // Each full band is 5 window transactions plus ⌈240 × 24 × 2 / 640⌉ = 18
    // pixel chunks. Fail the third pixel chunk of band 2.
    let per_band = 5 + (W * usize::from(BAND_ROWS) * 2).div_ceil(640);
    let fail_at = 2 * per_band + 7;
    let (b, result) = run(&Scene::new(60), Some(fail_at));
    assert!(result.is_err(), "present returns the bus error");
    let events = b.borrow().events.clone();
    assert_eq!(
        events.len(),
        fail_at + 1,
        "nothing is sent after the failure"
    );
    assert!(matches!(events.last(), Some(Ev::Failed(..))));
}
