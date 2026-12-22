<!-- README.md — what the detached ESP32-S3 ST7789 example is, how to build and test it, and what has not been verified. -->
# ESP32-S3 + ST7789 example (board-neutral, unverified)

This example draws a small rlvgl widget scene and sends it to an ST7789 SPI
panel from an ESP32-S3, through `rlvgl_platform::St7789Display` (feature
`st7789`). It is a detached crate: it has its own empty `[workspace]` table,
is not a member of the repository's root workspace, and is not published.

**Nothing in this example has been run on hardware.** No board has been
identified for it. The pins, bus settings and panel size are carried over
from an earlier community demo and have not been checked against any board's
documentation. Treat every value in `src/board.rs` as a placeholder to
replace with your own board's values before you flash anything.

## What it does

- `src/scene.rs` builds a widget tree from `rlvgl-widgets`: a `Container`
  background, two `Led` "eyes", a `Label` and a `Bar`. It renders the tree
  in ten horizontal bands of 240 × 24 pixels into one reusable band buffer
  (about 23 KB) and flushes each band as its own window with
  `St7789Display::try_flush`. A full 240 × 240 frame of rlvgl `Color`
  values would take about 230 KB of the chip's RAM; the panel keeps its own
  frame memory, so the example never holds a full frame.
- `src/main.rs` holds the esp-hal wiring, built only for the Xtensa target:
  SPI2 as a blocking bus wrapped in an `embedded-hal-bus` `ExclusiveDevice`
  (which drives CS), a D/C output and a reset output. It pulses the panel's
  reset line itself (the driver's `init` does not touch reset), runs
  `St7789Display::init` with `St7789Config::default()`, then redraws the
  scene every 100 ms while the progress bar advances. Errors from `new`,
  `init` and `try_flush` are reported over `esp-println`.
- There is **no backlight control**. If your panel's backlight is switched
  by a GPIO, the example leaves it as the board powers up; drive it yourself.
- There is no touch or other input device.

## Board facts (all unverified)

| Constant | Value | Meaning |
| --- | --- | --- |
| `PANEL_WIDTH` × `PANEL_HEIGHT` | 240 × 240 | panel size in pixels |
| `SPI_FREQUENCY_HZ` | 40 000 000 | SPI clock |
| `SPI_MODE` | 0 | CPOL 0, CPHA 0 |
| `PIN_SCLK` | GPIO 12 | SPI clock |
| `PIN_MOSI` | GPIO 11 | SPI data out |
| `PIN_CS` | GPIO 10 | chip select, active low |
| `PIN_DC` | GPIO 9 | data/command select |
| `PIN_RST` | GPIO 8 | panel reset, active low |
| `RESET_LOW_MS`, `RESET_RECOVERY_MS` | 10, 120 | reset pulse and wait |

`src/main.rs` binds the matching `GPIOnn` peripherals and halts at start-up
if they do not match the `PIN_*` constants, so change both together.

## Dependencies

The esp-hal wiring uses the esp-hal 1.3 family: esp-hal 1.3,
esp-bootloader-esp-idf 0.7, esp-backtrace 0.21, esp-println 0.19 and
esp-alloc 0.12. The older esp-hal 1.0 to 1.2 releases fail to link for the
ESP32-S3 with Xtensa Rust 1.100.0.0. The exact versions that were built are in
the committed `Cargo.lock`.

The lockfile also records the versions of the rlvgl crates this example uses
by path (`rlvgl-core`, `rlvgl-platform`, `rlvgl-widgets`, `rlvgl-api` and
`rlvgl-audio-meters-core`). When a release changes one of those versions, the
`--locked` builds below fail until this lockfile is refreshed in the same
change.

## Build for the ESP32-S3

You need Espressif's Xtensa Rust toolchain (`espup install`), which provides
the `esp` toolchain this directory's `rust-toolchain.toml` selects. CI uses
Xtensa Rust 1.100.0.0. Build **from this directory**, with `--locked` so the
build uses the dependency versions in this directory's `Cargo.lock`:

```sh
cd examples/esp32s3-st7789
cargo build --release --locked
```

Cargo reads `.cargo/config.toml` (target `xtensa-esp32s3-none-elf`,
`build-std`, linker script) and `rust-toolchain.toml` only from the
directory the build starts in and its parents. A build started from the
repository root with `--manifest-path` misses both: it either fails or
quietly builds the host stub instead of the firmware.

The firmware is
`target/xtensa-esp32s3-none-elf/release/rlvgl-esp32s3-st7789`. Flashing
needs [`espflash`](https://github.com/esp-rs/espflash)
(`cargo run --release` uses it as the runner); it is not part of this
repository's tooling.

## Host test

The scene and band renderer depend only on rlvgl crates, so they build for
the host. `tests/scene_wire.rs` renders the scene, flushes it through
`St7789Display` over a mock SPI bus and D/C pin, and checks the bytes: each
band's CASET/RASET/RAMWR window with the right D/C levels, that the bands
cover the 240 × 240 panel exactly once with 240 × 240 × 2 pixel bytes in
all, and that the decoded frame shows the widgets. From the repository
root:

```sh
cargo test --manifest-path examples/esp32s3-st7789/Cargo.toml --target x86_64-unknown-linux-gnu --locked
```

This is evidence about bytes on a mock bus only. It says nothing about a
real panel, colors on glass or throughput.

## Provenance

The pin assignment, the 40 MHz SPI Mode 0 bus settings, the 240 × 240 panel
size, the reset timing, the navy background and the position, size and color
of the two eye squares come from the `aibi_face_demo` example of the
maxi-tools/rlvgl fork (crate `platform-esp32s3`) by Maxi Boch (GitHub
`maxiboch`), taken under its `MIT OR Apache-2.0` declaration by rlvgl's MIT
election. That demo targeted esp-hal 0.22 and filled a framebuffer by hand;
this example is a rewrite for esp-hal 1.3 that draws through rlvgl's widgets. Governing spec:
`docs/panel/PANEL-00-CONCEPTS.md` (PANEL-02).
