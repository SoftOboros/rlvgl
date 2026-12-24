<!--
README.md - Top-level overview and navigation for rlvgl.
-->
<p align="center">
  <img src="./rlvgl-logo.png" alt="rlvgl" />
</p>

<span style="font-size:26px"><b>rlvgl</b></span> is a modular, idiomatic Rust reimplementation of LVGL (Light and Versatile Graphics Library).

rlvgl preserves the widget-based UI paradigm of LVGL while eliminating unsafe C-style memory management and global state. This library is structured to support no_std environments, embedded targets (e.g., STM32H7), and simulator backends for rapid prototyping.

The C version of LVGL is included as a git submodule for reference and test vector extraction, but not linked or compiled into this library.

## Current release status — 2026-12-23

Released **v0.2.7 / A2**, **v0.2.8**, **v0.2.9**, **v0.2.10** and **v0.2.11**
remain immutable source releases. The v0.2.8 owned-bridge maintenance release
allocated `rlvgl` 0.2.8, `rlvgl-api` 0.2.2, `rlvgl-core` 0.2.8,
`rlvgl-platform` 0.2.7 and `ratatui-rlvgl` 0.1.2; published core 0.2.7 remains
part of the unchanged A2 release. The v0.2.9 patch release (2026-12-22)
published `rlvgl` 0.2.9, `rlvgl-core` 0.2.9 and `rlvgl-widgets` 0.2.7, with a
line-stroke fix and arc and fontdue speedups contributed by
[thouters](https://github.com/thouters); see the
[v0.2.9 release notes](docs/releases/v0.2.9.md). The v0.2.10 patch release
(2026-12-22) published `rlvgl-platform` 0.2.8 and `rlvgl` 0.2.10, with fixes to
the optional ST7789 SPI panel driver adapted from the maxi-tools fork by
[Maxi Boch](https://github.com/maxiboch); see the
[v0.2.10 release notes](docs/releases/v0.2.10.md).
The v0.2.11 patch release (tag `v0.2.11` at `87d6a1f`, released on GitHub on
2026-12-23, with crates.io publication in progress at the time of writing)
allocates only `rlvgl` 0.2.11, and every other package keeps its released
version. It adds a detached ESP32-S3 + ST7789 example,
[examples/esp32s3-st7789](./examples/esp32s3-st7789/README.md), whose pin and
bus settings come from the same fork; it is compiled for the ESP32-S3 in CI
and has not been run on hardware. See the
[v0.2.11 release notes](docs/releases/v0.2.11.md).

The next release is the **Unreleased 0.3.0 line**, the memory-safety release
([release record](docs/releases/v0.3.0.md)). Its package allocations are:
- 0.3.0: `rlvgl`, `rlvgl-platform`, `rlvgl-widgets`, `rlvgl-ui` and
  `rlvgl-app-disco-demo`
- `rlvgl-app-demo` 0.2.6, `rlvgl-chips-stm` 0.2.1 and `rlvgl-playit` 0.2.5
- `rlvgl-api` 0.2.2 and `ratatui-rlvgl` 0.1.2, unchanged from v0.2.8, and
  `rlvgl-core` 0.2.9, unchanged from v0.2.9

Breaking changes in `rlvgl-platform`:
- APIs that hand raw pointers to DMA engines are now `unsafe fn`.
- `MicCapture::init` takes and keeps `&'static mut` banks. Completed audio is
  read through `process_ready`, which refuses the bank BDMA is writing
  ([DISCO ERRATA-004 and ERRATA-010](docs/disco-platform-guide/ERRATA.md)).
- Fixed-address bring-up diagnostics are written only with the new `disco_diag`
  feature.

These are candidate allocations, not a registry installation promise or a new
release tag. Source release, package publication and family/hardware
qualification have separate gates.

The current source uses unmodified official Ratatui 0.30.2, its `ratatui-core` 0.1.2
primitives and the RLVGL-owned bridge at `crates/ratatui-rlvgl`. Start with the
[v0.2.8 owned-bridge maintenance guide](docs/releases/owned-bridge-maintenance.md) for the
package matrix, bounded compatibility APIs, native snapshot flow and release
checks. The [October 13 family snapshot](docs/releases/v0.2.7-successor-family-state-20261013.md)
retains its historical allocations and evidence; use the maintenance guide, the
release notes and owning amendments for subsequent changes and remaining gates. Existing versioned examples retain their historical context.

## Goals
Package: `rlvgl`
- Preserve LVGL architecture and layout system
- Replace C memory handling with idiomatic Rust ownership
- Support embedded display flush/input via embedded-hal
- Enable widget hierarchy, styles, and events using Rust traits
- Use existing Rust crates where possible (e.g., embedded-graphics, heapless, tinybmp)

## Features
- no_std + allocator support with simulator-friendly std features
- Modular workspace crates for core widgets, platform backends, UI helpers, API bindings, and i18n
- `rlvgl-creator` support for asset preparation, vendor database browsing, and STM32 BSP generation from CubeMX `.ioc` files
- Application Schema (`rlvgl-app/v0`) — declarative `app.yaml` manifest plus `rlvgl-creator app from-yaml` orchestrator emit a buildable Cargo crate from one source of truth (BSP, assets, state machine, i18n, theme, layouts, per-prong main glue). See [`docs/app-schema/`](docs/app-schema/).
- Vendor chip database crates and generated STM BSP crates for board-aware tooling
- Flagship STM32H747I-DISCO demo covering DSI display, touch, SDRAM, SD/MMC, audio, and DMA2D-assisted rendering
- Motion, compositor, dirty-region, and accelerated blitting primitives for richer embedded UIs
- Pluggable display and input backends for both embedded targets and host simulation
- Optional Lottie support for dynamic playback and offline asset conversion workflows

## Project Structure
- [core](./core/README.md) – Widget base trait, layout, event dispatch
- [widgets](./widgets/README.md) – Rust-native reimplementations of LVGL widgets
- [platform](./platform/README.md) – Display/input traits and HAL adapters
- [network](./network/README.md) – Portable network configuration, retry, SNTP, and clock holdover
- [ui](./ui/README.md) – Higher-level UI components
- [examples/apps/demo](./examples/apps/demo/README.md) – Packaged demo application crate
- [examples/apps/network-time](./examples/apps/network-time/README.md) – Portable 128x64 monochrome network-time app
- [examples/beetle-esp32c6](./examples/beetle-esp32c6/README.md) – DFR1117 ESP32-C6 host for the shared I2C network clock
- [examples/esp32s3-st7789](./examples/esp32s3-st7789/README.md) – Detached ESP32-S3 example driving an ST7789 SPI panel through rlvgl widgets (board-neutral; pins unverified on hardware)
- [api](./api/src/lib.rs) – Shared ABI types for bindings and coprocessor integrations
- [i18n](./i18n/README.md) – Compile-time translations with runtime-selectable locale blobs
- [chipdb](./chipdb/README.md) – Vendor chip databases used by creator and BSP generation
- [chips/stm/bsps](./chips/stm/bsps/README.md) – Generated STM32 BSP modules
- [rlvgl-creator](./src/bin/creator/README.md) – Asset and BSP workflows for command-line and UI tooling
- [examples](./examples/README.md) – Sample applications and board demos
- [docs](./docs/README.md) – Project documentation and task lists
- [docs/disco-tutorial](./docs/disco-tutorial/README.md) – Progressive, chapter-by-chapter guide to building the STM32H747I-DISCO demo from scratch
- [docs/disco-platform-guide](./docs/disco-platform-guide/README.md) – Volume II: bare-metal STM32H747I-DISCO platform bring-up, SVD/PAC limits, AXI holdoff, and the star crawl in full detail
- [docs/disco-test-and-debug](./docs/disco-test-and-debug/README.md) – Volume III: how to test and debug across the host simulator, UEFI/QEMU, and hardware, including playit automation and VS Code + probe-rs + GDB
- [docs/disco-freertos-guide](./docs/disco-freertos-guide/README.md) – Volume IV: FreeRTOS preemptive tasks, interrupt-driven I2C4 touch, single-buffer rendering, joystick navigation
- [docs/disco-zephyr-guide](./docs/disco-zephyr-guide/README.md) – Volume V: Zephyr C+Rust hybrid, video mode vs adapted command mode, DMA2D pipeline, CSleep/LPENR fix
- [docs/sctd-tutorial](./docs/sctd-tutorial/README.md) – State Chart Tutorial Demo guide: SCXML machines, Qt media-player graphics, and reactive bindings
- [docs/ratatui-tutorial](./docs/ratatui-tutorial/README.md) – Ratatui ↔ rlvgl integration from retained cells through the STM32H747I-DISCO bare-metal display path
- [lvgl](https://github.com/lvgl/lvgl) – upstream C library (vendored as a git submodule under `lvgl/`; not mirrored on the site)

## Building Binary Targets

The workspace ships several user-facing binaries. Their package names,
required targets, and applicable feature flags differ enough that it is best to
treat them individually instead of relying on `cargo build --workspace`. Common
binaries have top-level `make` targets — run `make help` to see them all, or
`make build-all-bins` to build the main binary set in one command.

### Host tools and simulators

| Binary | Package | Make target | Cargo command |
| --- | --- | --- | --- |
| `rlvgl-creator` | `rlvgl` | `make build-creator` | `cargo build -p rlvgl --bin rlvgl-creator --features creator` |
| `rlvgl-sim` | `rlvgl-example-sim` | `make build-sim` | `cargo build -p rlvgl-example-sim --bin rlvgl-sim --features png,jpeg,gif,qrcode,fontdue` |
| `rlvgl-disco-sim` | `rlvgl-example-disco-sim` | `make build-disco-sim` | `cargo build -p rlvgl-example-disco-sim --bin rlvgl-disco-sim` |
| `rlvgl-sctd-sim` | `rlvgl-example-disco-sim` | n/a | `cargo build -p rlvgl-example-disco-sim --bin rlvgl-sctd-sim` |
| `rlvgl-uefi-disco` | `rlvgl-example-uefi-disco` | `make build-uefi-disco` | `cargo build --manifest-path examples/uefi-disco/Cargo.toml --target aarch64-unknown-uefi --bin rlvgl-uefi-disco` |
| `rlvgl-uefi-sctd` | `rlvgl-example-uefi-disco` | n/a | `cargo build -p rlvgl-example-uefi-disco --bin rlvgl-uefi-sctd --target aarch64-unknown-uefi` |

Notes: `rlvgl-creator` is gated behind the `creator` feature; add `creator_ui`
for the desktop UI. `rlvgl-sim` accepts `--no-default-features` for a lean
build. `rlvgl-uefi-disco` is intentionally excluded from the workspace.

### STM32H747I-DISCO firmware

The firmware package is `rlvgl-example-disco` and it produces three binaries from
the same crate:

| Binary | Required target | Required feature | Make target | Cargo command |
| --- | --- | --- | --- | --- |
| `rlvgl-stm32h747i-disco` | `thumbv7em-none-eabihf` | `cm7` | `make build-disco` | `RUSTFLAGS="-C target-cpu=cortex-m7" cargo build --target thumbv7em-none-eabihf -p rlvgl-example-disco --bin rlvgl-stm32h747i-disco --features cm7,splash,desktop,dma2d,cpu_stats,qspi_flash,sd_storage,audio` |
| `rlvgl-stm32h747i-sctd` | `thumbv7em-none-eabihf` | `cm7,sctd` | n/a | `RUSTFLAGS="-C target-cpu=cortex-m7" cargo build --target thumbv7em-none-eabihf -p rlvgl-example-disco --bin rlvgl-stm32h747i-sctd --features cm7,sctd,dma2d` |
| `rlvgl-stm32h747i-disco-cm4` | `thumbv7em-none-eabihf` | `cm4` | `make build-disco-cm4` | `RUSTFLAGS="-C target-cpu=cortex-m7" cargo build --target thumbv7em-none-eabihf -p rlvgl-example-disco --bin rlvgl-stm32h747i-disco-cm4 --features cm4` |

`make build-disco{,-release}` also runs `rust-objcopy` to emit `.hex` and
`.bin` artifacts beside the ELF.

### Playit test runners

Every binary that supports the playit automation protocol has a matching
make target that builds it (where applicable) and runs the playit test
suite against it:

| Target | Make target | Description |
| --- | --- | --- |
| Disco-demo controller (no_std) | `make test-disco-demo` | `cargo test -p rlvgl-app-disco-demo` — 26 unit tests |
| Disco simulator (host) | `make test-disco-sim` | Builds `rlvgl-disco-sim` and runs the Rust + Node.js suites over a TCP playit socket |
| UEFI disco (QEMU) | `make test-uefi-disco` | Builds `rlvgl-uefi-disco`, boots it headless under QEMU, and runs the Node.js suite over the pl011 UART |
| STM32H747I-DISCO hardware | `make test-stm32h747i-disco` | Bridges `/dev/cu.usbmodem*` (ST-Link VCP) to TCP and runs the Node.js suite against live firmware |
| All of the above | `make test-playit-all` | Runs every suite in sequence |

The hardware runner depends on flashing `make build-disco` first; the UEFI
runner depends on `qemu-system-aarch64` plus EDK2 firmware (`brew install
qemu` on macOS provides both). See `playit/README.md` for the full wire
protocol.

Only the STM32H747I-DISCO package understands the following board-specific
feature flags: `splash`, `desktop`, `dma2d`, `cpu_stats`, `audio`,
`qspi_flash`, `sd_storage`, `c_hal`, `c_hal_cm4`, `pac_sdram_init`,
`sdram_ramtest`, `hal_sdram`, `backlight_pwm`, `semihosting`, and `bsp_log`.
They are all opt-in; `default = []`.

### Where to find feature details

Every crate in the workspace now has an `OPTIONS.md` file next to its
`Cargo.toml`. Start with the umbrella crate's [OPTIONS.md](./OPTIONS.md), then
use the crate-local file for the package you are building:

- [examples/sim/OPTIONS.md](./examples/sim/OPTIONS.md)
- [examples/disco-sim/OPTIONS.md](./examples/disco-sim/OPTIONS.md)
- [examples/stm32h747i-disco/OPTIONS.md](./examples/stm32h747i-disco/OPTIONS.md)
- [examples/uefi-disco/OPTIONS.md](./examples/uefi-disco/OPTIONS.md)
- [src/bin/creator/README.md](./src/bin/creator/README.md) for CLI and UI workflow details

## Vendor chip databases

Vendor-specific board definitions live in the [`chipdb/`](./chipdb/README.md) crates. The
`tools/gen_pins.py` helper aggregates raw vendor inputs into JSON
blobs, while `tools/build_vendor.sh` orchestrates generation and stamps
license files. When building a vendor crate, set `RLVGL_CHIP_SRC` to the
directory containing these JSON files so the build script can embed them
via `include_bytes!`.

## STM32CubeMX BSP generation

`rlvgl-creator` 🆕 converts STM32 CubeMX `.ioc` projects into board support
stubs. Generated modules ship in
[`rlvgl-bsps-stm` 🆕](./chips/stm/bsps/README.md). The older `board`
overlay support remains but is deprecated.

## BSP Generator (`rlvgl-creator`)

`rlvgl-creator` 🆕 offers a two-stage pipeline for board support packages:

1. **Import** vendor project files (e.g., STM32CubeMX `.ioc`, NXP `.mex`,
   RP2040 YAML). Each adapter mines the vendor data and emits a small, vendor-neutral
   YAML **IR** describing clocks, pins, DMA and peripherals.
2. **Generate** Rust initialization code by rendering MiniJinja templates
   against the IR. Users may choose from built-in template packs or provide
   their own.

The STM32CubeMX adapter also parses PLL multipliers and peripheral kernel
clock selections so that clock setup can be generated alongside pin
configuration.

No per-chip tables are maintained. Class-level rules are reused across
instances and vendors. Alternate functions are derived from embedded vendor
databases generated from the official XML sources; no external JSON is
required at generation time. Reserved SWD pins (`PA13`, `PA14`) are rejected
unless explicitly allowed.

Typical flow:

```bash
rlvgl-creator platform import --vendor st --input board.ioc --out board.yaml
rlvgl-creator platform gen --spec board.yaml --templates templates/stm32h7 \
  --out src/generated.rs
```

Alternate-function numbers are computed from the embedded database at runtime
by `rlvgl-creator`, so there is no need to generate or pass a JSON file.

To package vendor chip databases for testing or publishing, run:

```bash
tools/build_vendor.sh
RLVGL_CHIP_SRC=chipdb/rlvgl-chips-stm/generated cargo build -p rlvgl-chips-stm
```

For a full asset workflow overview see the [rlvgl-creator 🆕 README](./README-CREATOR.md).
Command details live in [docs/creator/CLI.md](./docs/creator/CLI.md).

### IR schema

The import step emits a concise YAML specification describing the board:

```yaml
mcu: STM32H747XIHx
package: LQFP176
power: { supply: smps, vos: scale1 }
clocks:
  sources: { hse_hz: 25000000 }
  pll:
    pll1: { m: 5, n: 400, p: 2, q: 4, r: 2 }
  kernels: { usart1: pclk2 }
pinctrl:
  - group: usart1-default
    signals:
      - { pin: PA9,  func: USART1_TX, af: 7, pull: none, speed: veryhigh }
      - { pin: PA10, func: USART1_RX, af: 7, pull: up,   speed: veryhigh }
peripherals:
  usart1:
    class: serial
    params: { baud: 115200, parity: none, stop_bits: 1 }
    pinctrl: [ usart1-default ]
reserved_pins: [ PA13, PA14 ]
```

Field summary:

- `mcu`, `package` – identifiers from the vendor project.
- `power` – supply configuration; values map directly to HAL calls.
- `clocks` – input frequencies (`sources`), PLL multipliers (`pll`) and
  per‑peripheral kernel selections (`kernels`).
- `pinctrl` – groups of pins with their functions, alternate functions,
  pulls and speeds.
- `peripherals` – map of peripheral instances keyed by name (`usart1`),
  each with a `class` (e.g. `serial`) and optional `params`.
- `dma`, `interrupts` – optional arrays describing DMA requests and IRQ
  priorities.
- `reserved_pins` – pins that must not be reconfigured (e.g. SWD).

### Template helpers

MiniJinja templates can use the following filters:

- `pin_var` – convert a pin like `PA9` into the variable name `pa9`.
- `periph_num` – extract trailing digits from a peripheral name
  (`usart12` → `12`).
- `af_alt` – render an alternate-function number for
  `into_alternate::<AF>()` (`7` → `<7>`).

Per-peripheral BSP rendering supplies `has_c_ffi` when the output board directory
already contains a concrete `c_ffi.rs`. The board module and PAC template use the
same capability: supported boards retain feature-gated C delegation, while boards
without that module keep the existing Rust register paths even when `c_hal` is
enabled elsewhere in the crate. The generator preserves the existing FFI file and
creates no replacement or stub. Split-core output checks its own directory;
one-file PAC output does not delegate through a board module.

Users may supply custom templates by pointing `--templates` at any
directory; the filters above are always available.

See [`docs/creator/BSP-STATUS.md`](./docs/creator/BSP-STATUS.md) for remaining work.

## Status

As-built. See [docs](./docs/README.md) for component-by-component progress and outstanding tasks.

`v0.2.5` extends the embedded UI product stack with reactive Qt/QML emission,
SCXML Tutorial Demo payloads, and the release documentation needed to build the
same SCTD app across simulator, STM32H747I-DISCO, UEFI, and ESP32-P4 hosts.

## Quick Example

```rust
use rlvgl_core::widget::Rect;
use rlvgl_widgets::label::Label;

fn main() {
    let mut label = Label::new(
        "hello",
        Rect {
            x: 0,
            y: 0,
            width: 100,
            height: 20,
        },
    );
    label.style.bg_color = rlvgl_core::widget::Color(0, 0, 255, 255);
    // Rendering would use a DisplayDriver implementation.
}
```

## Testing

Run host-based tests with the default toolchain:

```bash
cargo test --workspace
```

Cross-target tests (e.g., `thumbv7em-none-eabihf`) require a linker. Cargo
defaults to `arm-none-eabi-gcc`, but you can avoid installing GCC by adding
the `rust-lld` component and configuring:

```bash
rustup component add rust-lld
```

```toml
[target.thumbv7em-none-eabihf]
linker = "rust-lld"
```

See [docs/CROSS-TESTING.md](docs/CROSS-TESTING.md) for troubleshooting tips.

## Coverage

LLVM coverage instrumentation is configured via `.cargo/config.toml` and the
`coverage` target in the `Makefile`. Run `make coverage` to execute the tests
with instrumentation and generate an HTML report under `./coverage/`.

## [rlvgl crate](https://crates.io/crates/rlvgl)
- The link above is for the top crate which bundles the others and includes the simulator.
- [rlvgl-core crate](https://crates.io/crates/rlvgl-core)
- [rlvgl-widgets crate](https://crates.io/crates/rlvgl-widgets)
- [rlvgl-platform crate](https://crates.io/crates/rlvgl-platform)
- [rlvgl-ui crate](https://crates.io/crates/rlvgl-ui)
- [rlvgl-i18n crate](https://crates.io/crates/rlvgl-i18n)

Run the following Cargo command in your project directory:
```bash
cargo add rlvgl
```
Or add the following line to your Cargo.toml:
```toml
rlvgl = "0.3.0"
```

## Community
- [Code of Conduct](./CODE_OF_CONDUCT.md)
- [Contributor notes](./AGENTS.md)

## Dockerhub
The build image used by the Github worflow for this repo is publiclly available on [Dockerhub](https://hub.docker.com/r/iraa/rlvgl).
```bash
docker pull iraa/rlvgl:latest
```

Consult the [Dockerfile](https://github.com/SoftOboros/rlvgl/blob/main/Dockerfile) for details on the build environment.

Other useful helper scripts may be found in [`/scripts`](https://github.com/SoftOboros/rlvgl/blob/main/scripts).

## License
rlvgl is licensed under the MIT license. See [LICENSE](./LICENSE) for more details.
Third-party license notices are summarized in [NOTICES.md](./NOTICES.md).

## More Information

For more information, visit [softoboros.com](https://softoboros.com).

<p>
  <a href="https://softoboros.com">
    <img src="./assets/branding/Softoboros-Letter-Logo.svg" alt="Softoboros" width="240" />
  </a>
</p>
