<!-- PANEL-00-CONCEPTS.md — Ratified root concepts for the PANEL (SPI panel drivers) family: ST7789 driver fixes and an ESP32-S3 example taken in from the maxi-tools/rlvgl fork. -->
# PANEL-00-CONCEPTS — SPI Panel Drivers: ST7789 Fixes and ESP32-S3 Example Intake

**Document ID:** PANEL-00-CONCEPTS
**Status:** Ratified 2026-12-22 at revision 0.3.0 (owner: "Ratify", §15 0.4.0); revision 0.5.0 ratified 2026-12-22 (owner: "Ratify", §15 0.6.0); revision 0.7.0 amended and ratified 2026-12-22 by the owner's answers (INV-PANEL-8 dependency pins and lockfile, §15 0.7.0). All PCDNs are owner-resolved. Normative for PANEL scope, driver behavior, crate boundary and intake rules; PANEL-01 and PANEL-02 stay gated by their obligations (§12). Target release line: rlvgl v0.2.10 (patch) for PANEL-01, merged 2026-12-22 (`GATE-012`). Target release line for PANEL-02: rlvgl v0.2.11 (patch, `GATE-017`). Text that revision 0.5.0 marks as superseded is kept for the record and is no longer normative.
**Revision:** 0.7.2 (editorial: records the gates PANEL-02 met in v0.2.11 and the form of its CI on the 0.3.0 line; last normative revision 0.7.0, which amends INV-PANEL-8's dependency pins to the esp-hal 1.3 family and adds a committed lockfile, ratified by the owner's answers; earlier ratified content: 0.5.0 as of commit `9867f12`)
**Date:** 2026-12-23
**Owner / ratifier:** Ira Abbott
**Canonical path:** `docs/panel/PANEL-00-CONCEPTS.md`

## §0 Authority Policy

The discipline is owned by the current parent [SBC-00 concepts document](https://github.com/iraabbott/softoboros.com/blob/ddafeb3ffb20ab4ff924b925d88ca47577f2bafb/docs/spec-before-code/docs/SBC-00-CONCEPTS.md) and Addenda [B](https://github.com/iraabbott/softoboros.com/blob/ddafeb3ffb20ab4ff924b925d88ca47577f2bafb/docs/spec-before-code/docs/SBC-00-ADDENDUM-B.md), [C](https://github.com/iraabbott/softoboros.com/blob/ddafeb3ffb20ab4ff924b925d88ca47577f2bafb/docs/spec-before-code/docs/SBC-00-ADDENDUM-C.md) and [D](https://github.com/iraabbott/softoboros.com/blob/ddafeb3ffb20ab4ff924b925d88ca47577f2bafb/docs/spec-before-code/docs/SBC-00-ADDENDUM-D.md) at `ddafeb3ffb20ab4ff924b925d88ca47577f2bafb`, used without modification. The owner, Ira Abbott, ratified this document on 2026-12-22 (§15 0.4.0), and ratified revision 0.5.0 the same day (§15 0.6.0). Ratification was the owner's own act; recording it does not perform it, and this document grants no roles. Ratification makes §1–§12 normative and opens PANEL-01 and PANEL-02 to execution under their gates. It does not by itself authorize a manifest, version, receipt, CI or release change: PANEL-01 waited on `GATE-008`, the CRATES-CI amendment for v0.2.10 under an owner-accepted PCDN there, which CRATES-CI §15 amendment 0.1.42 (PCDN-49) met on 2026-12-22 (§15 0.4.1), and on `GATE-012`, the v0.2.10 patch-branch route, which the merge of SoftOboros/rlvgl#233 met on 2026-12-22 (§15 0.5.0). Ratification allocates no version. Every other obligation in §12 stays open until met.

This document owns only the following:

- the PANEL family's scope (§1–§2);
- the ST7789 driver behavior in §5–§7;
- the crate and example boundary in §8;
- the intake and evidence rules in §9.

It does not own the ST7789 instruction set (the Sitronix ST7789 datasheet does, §4), the `DisplayDriver` trait, the `display-interface`/`embedded-hal` transport traits, or anything about versions, receipts or CI lanes (CRATES-CI-00 owns those, §10). [ERRATA.md](ERRATA.md) is the family's living log. Normative keywords follow SBC's RFC 2119/8174 relationship, used without modification.

Owner direction recorded before drafting, 2026-12-21: the family home is "New family PANEL (Recommended)", and the timing is "After 0.3.0 (Recommended)". Release 0.3.0 ships the ST7789 driver unchanged. This intake lands in a later release and does not touch the 0.3.0 candidate, its release record, or CRATES-CI's current amendments. *Timing superseded 2026-12-22 by the owner direction below; the family-home direction stands.*

Owner decision recorded after drafting, 2026-12-21: asked "Take the other ten PANEL-00 decisions on my recommended answers?", the owner answered "Accept all". Revision 0.2.0 writes those ten leans (`PCDN-PANEL-00-001` to `-010`) into the normative text. Accepting them is not ratification. This document stays a draft until `GATE-004`, and `PCDN-PANEL-00-011` keeps three open sub-points (`GATE-005`). *The three sub-points were resolved 2026-12-22; see below.*

Owner direction on timing, 2026-12-22, superseding "After 0.3.0 (Recommended)": asked "Should the ST7789 fix ship as a 0.2.x patch instead of waiting for 0.3.0?", the owner answered "Ship as 0.2.x patch", then named the release: "v0.2.10 to be exact". PANEL-01 therefore lands on the 0.2 line in the v0.2.10 patch release, by the procedure v0.2.9 used: a `v0.2.10` patch branch cut from `main`, then a pull request into `main` (`GATE-012`). PANEL still does not edit the unreleased 0.3.0 candidate, which receives the fix when it rebases onto `main` (NONGOAL-007). PANEL names the version obligation and CRATES-CI allocates it (`GATE-008`). The lead's working assumption, which is not an owner-accepted allocation, is `rlvgl-platform` 0.2.8 and the root `rlvgl` crate 0.2.10.

Owner decisions recorded 2026-12-22: the owner answered the lead's three questions on `PCDN-PANEL-00-011` (§12). The fork author publishes `rlvgl-maxi-tools`; rlvgl's docs gain a community crates page that lists it once published (`GATE-016`); and rlvgl promises nothing about it beyond semver and links to it once published. Revision 0.3.0 records these decisions and the timing direction. They are not ratification. This document stays a draft until `GATE-004`. *Ratified 2026-12-22; see below.*

Owner act recorded 2026-12-22: asked "Do you ratify PANEL-00 at revision 0.3.0?", the owner, Ira Abbott, answered "Ratify". `GATE-004` is met (§15 0.4.0).

Owner direction recorded 2026-12-22, after v0.2.10 merged (change of plan): "let's carve out the maxi-tools S3 support into v0.2.11 similarly.  We then base out v0.3.0 on the last v0.2.x one we exhaust the useful external incorporations, retaining contribution via merge commit." The owner then answered four questions from the lead. On the form of the S3 support: "Example, as ratified (Recommended)", so PANEL-02 is the detached example of INV-PANEL-8, it is not shrunk, and the `rlvgl-maxi-tools` offer (`PCDN-PANEL-00-011`) stands unchanged. On the toolchain: "Install in WSL (Recommended)" (§12, toolchain precondition). On the board: "No board yet", so v0.2.11 ships the example board-neutral (INV-PANEL-8). On the version: "Bump root rlvgl only (Recommended)", so root `rlvgl` goes from 0.2.10 to 0.2.11 and no other crate changes; that allocation is CRATES-CI's, recorded there in a separate change (expected PCDN-50, §15 amendment 0.1.43), which PANEL does not write. On CI: "we will also need the extensa chain in the pipeline for this, right?  Along with some tests?" and "or at least compile proof ...", and, on ordering against a wider CI image refresh, "S3 first, refresh second (Recommended)" (`GATE-010`, `GATE-018`, `PCDN-PANEL-00-004`). Revision 0.5.0 drafts these into the text. It is not ratified. *Ratified 2026-12-22; see below.* The 0.3.0 candidate is not edited (NONGOAL-007); per the owner's direction, v0.3.0 is later based on the last v0.2.x release, once the useful external contributions are taken in.

Owner act recorded 2026-12-22: asked "Do you ratify PANEL-00 revision 0.5.0 for v0.2.11: ratify, or not yet?", the owner, Ira Abbott, answered "Ratify". Revision 0.5.0's drafted text is normative, and the text it marks as superseded is no longer normative (§15 0.6.0). This authorizes PANEL-02 under its gates; it allocates no version and changes no manifest, receipt, CI step or release record.

Owner decisions recorded 2026-12-22, after the example was first built: asked which of two conflicting ratified clauses should change, INV-PANEL-8's dependency pins or `GATE-010`'s Xtensa Rust version, with the statement "Your choice is recorded as ratifying that amendment.", the owner answered "Move to esp-hal 1.3 (Recommended)". Asked whether the example should commit its own `Cargo.lock`, the owner answered "Commit a lockfile (Recommended)". Revision 0.7.0 writes both answers into INV-PANEL-8 and is ratified by them (§15 0.7.0). It allocates no version and changes no CI step or receipt; those stay CRATES-CI's.

## §1 Purpose

PANEL is the family for **SPI-attached display panel drivers** in `rlvgl-platform`, together with the examples that drive them. Its first member is the ST7789 controller. The scope admitted now is:

1. fixing the existing `st7789` driver (`platform/src/st7789.rs`) so that its wire output matches the controller's framing, and adding an initialization path and guards;
2. adding an ESP32-S3 example (`examples/esp32s3-st7789/`) that renders through rlvgl onto an ST7789 panel.

Both items come from the fork maxi-tools/rlvgl (§9). Item 1 ships in the v0.2.10 patch release (§0). Item 2 publishes nothing (INV-PANEL-8). *Added 0.5.0, ratified 2026-12-22, §15 0.6.0:* item 2 ships in the v0.2.11 patch release, which bumps only the root `rlvgl` crate by CRATES-CI's allocation (§0, `GATE-017`). *Superseded 0.4.1 text:* "Item 2 publishes nothing (INV-PANEL-8) and is not tied to a release." Future phases are named in §14 but not admitted: the DMA flush path (BACKEND-ARCHITECTURE §G row 2) and further panel controllers.

## §2 Problem Statement

The baseline is `main` at `7cd4875` (tag v0.2.9), whose `platform/Cargo.toml` is at the published `rlvgl-platform` version, 0.2.7. Its driver has never had a host or hardware consumer. It is byte-identical to the candidate driver at `4dd9029` (`release/v0.1.9`), against which the defects were first diagnosed, so the published `rlvgl-platform` 0.2.7 carries all five. `docs/releases/roadmap-pre-v0.2.md:34` marks it done, but BACKEND-ARCHITECTURE §G row 1 (`docs/rendering/BACKEND-ARCHITECTURE.md:89`) and TEST-STRATEGY T-06 (`docs/TEST-STRATEGY.md:17`) are unchecked. A host wire capture in the intake evaluation shows the driver deviating from ST7789 framing. Five defects are diagnosed in [ERRATA.md](ERRATA.md):

| Errata | Evidence on `main` at `7cd4875` (the file is byte-identical at `4dd9029`) |
| --- | --- |
| ERRATA-001 | `platform/src/st7789.rs:37-50`: CASET/RASET address bytes are sent with D/C low. |
| ERRATA-002 | `platform/src/st7789.rs:69`: the green mask `0b111_000` sends `0x07E0` as `0x07C0`. |
| ERRATA-003 | `platform/src/st7789.rs:66-71`: one SPI transaction per pixel; errors are discarded. |
| ERRATA-004 | `platform/src/st7789.rs:35-52,64-73`: no bounds or pixel-count guard. |
| ERRATA-005 | `platform/src/st7789.rs:13-32`: no way to initialize the panel. |

The fork's driver (`platform-esp32s3/src/lib.rs`) has nothing ESP-specific in it. It is a generic `embedded-hal` 1.0 ST7789 driver whose output matched the datasheet framing byte for byte in the evaluation's host harness. Its value is as a fix to the shared driver, not as a new crate. The repository has no ST7789 consumer and no ESP32-S3 SPI-panel example.

## §3 Canonical Glossary [Normative]

The `TERM-NNN` labels below, like the `GATE-NNN` and `NONGOAL-NNN` labels in §11–§12, are **document-local row labels**. They are not SBC §8 identifier grammars: the pinned SBC §8 set is closed and does not include them. They do not resolve across documents. The family-scoped handles are `INV-PANEL-<N>`, `PCDN-PANEL-00-NNN` and the errata ids.

| Term | Definition | Relationship | Label |
| --- | --- | --- | --- |
| **Panel** | A display module whose own controller holds the frame memory and is written over a serial bus. | Owned here: PANEL scope is SPI-attached panels. | TERM-001 |
| **Command byte** | An ST7789 instruction byte, sent with D/C low. | As defined in the ST7789 datasheet; used without modification. | TERM-002 |
| **Parameter byte** | A byte that follows a command byte and is read as that command's argument or pixel data, sent with D/C high. | As defined in the ST7789 datasheet; used without modification. | TERM-003 |
| **D/C line** | The data/command select signal. | As defined by `display-interface` 0.5 `WriteOnlyDataCommand`: `send_commands` drives it low and `send_data` high; used without modification. | TERM-004 |
| **Address window** | The column range (CASET 0x2A) and row range (RASET 0x2B) that RAMWR (0x2C) fills. | As defined in the ST7789 datasheet; used without modification. | TERM-005 |
| **RGB565** | 16-bit pixel encoding selected by COLMOD parameter 0x55. | As defined in the ST7789 datasheet; adapted: §5 fixes the mapping from rlvgl `Color` and the byte order. | TERM-006 |
| **Flush** | Writing one rectangle of pixels to the display. | As defined by `DisplayDriver::flush` (`platform/src/display.rs:17-22`); used without modification. | TERM-007 |
| **Chunk** | One `send_data` call that carries at most 640 pixel bytes. | Owned here (§6). | TERM-008 |
| **Guard** | A check on the window and the pixel count made before any byte reaches the bus. | Owned here (§6). | TERM-009 |
| **Init sequence** | The software commands that take the controller from reset to displaying. | Owned here (§7); adapted from the fork. | TERM-010 |
| **Detached example** | An example crate with its own empty `[workspace]` table, built with `--manifest-path`. | As used in `CLAUDE.md:286-292`; used without modification. | TERM-011 |
| **Intake** | Taking code from an external fork into rlvgl under this family. | Owned here (§9). | TERM-012 |
| **Bench round** | A recorded run on a physical, identified board and panel. | Owned here (§9, INV-PANEL-11). | TERM-013 |

## §4 Source-of-Truth Map [Normative]

| Concept | Authoritative owner | Implementation / evidence |
| --- | --- | --- |
| ST7789 command codes, D/C framing, parameter order, COLMOD encoding, minimum init delays | Sitronix ST7789 controller datasheet (upstream). No copy is in the repository; the revision is pinned and filed at `GATE-009`. | `platform/src/st7789.rs`; host wire test (`GATE-006`) |
| Flush contract and screen geometry | `DisplayDriver` trait, `platform/src/display.rs:9-26` (unchanged) | `St7789Display`'s `DisplayDriver` impl |
| D/C transport semantics | `display-interface` 0.5 `WriteOnlyDataCommand`; `display-interface-spi` 0.5 `SPIInterface`; `embedded-hal` 1.0 `SpiDevice`/`OutputPin` | `platform/Cargo.toml:18-20,68` |
| Driver framing, packing, chunking, guards, init, API surface | This document, §5–§8 | `platform/src/st7789.rs` (PANEL-01) |
| Example HAL wiring | The example crate; esp-hal upstream | `examples/esp32s3-st7789/` (PANEL-02) |
| Versions, `rust-version`, receipts, CI workflow steps | CRATES-CI-00 (`docs/crates-ci/CRATES-CI-00-CONCEPTS.md` §5, §15) | `scripts/crates_ci_workspace_contexts.json`, `.github/workflows/ci.yml` |
| Board pins and chip data | CHIPS-ESP (`chipdb/rlvgl-chips-esp/`), once a board is identified | None yet. PANEL-02 starts board-neutral; the Waveshare ESP32-S3-LCD-1.54 is the board for `GATE-011` (INV-PANEL-8, `PCDN-PANEL-00-006`) |
| Errata, amendment and identifier grammar | Pinned SBC and Addenda B/C/D | [ERRATA.md](ERRATA.md); generated spec index |

## §5 Wire Framing [Normative]

- **INV-PANEL-1 — Command/parameter framing.** The driver MUST send every ST7789 command byte with D/C low and every parameter byte and pixel byte with D/C high. To program a window it MUST send, in order: CASET (0x2A) followed by four parameter bytes, start-column high, start-column low, end-column high, end-column low; then RASET (0x2B) followed by the same four for rows; then RAMWR (0x2C); then the pixel bytes. It MUST NOT pass a parameter byte through `send_commands`. This corrects ERRATA-001.
- **INV-PANEL-2 — RGB565 packing.** For each `Color(r, g, b, a)` the driver MUST send the 16-bit word `((r >> 3) << 11) | ((g >> 2) << 5) | (b >> 3)`, most significant byte first, which is the order COLMOD 0x55 expects. The driver MUST ignore `a` and MUST NOT blend. Reference vectors: `(0, 255, 0)` → `07 E0`; `(0, 28, 0)` → `00 E0`; `(255, 255, 255)` → `FF FF`; `(255, 0, 0)` → `F8 00`; `(0, 0, 255)` → `00 1F`. This corrects ERRATA-002.

## §6 Flush Transport and Guards [Normative]

- **INV-PANEL-3 — Bounded chunked flush.** The driver MUST stage pixel bytes in a fixed buffer of at most 640 bytes (320 pixels) with no per-flush heap allocation. It MUST send each full chunk with one `send_data` call and the remainder with one further call, so a flush of N pixels uses ⌈2N / 640⌉ data transactions. At the first interface error it MUST stop: no later chunk of that flush may be sent. This corrects ERRATA-003. Changing the 640-byte bound requires a §15 amendment.
- **INV-PANEL-4 — Guards before the bus.** Before any byte of a flush reaches the interface, the driver MUST check that `width > 0`, `height > 0`, `x >= 0`, `y >= 0`, `x + width <= panel width`, `y + height <= panel height` and `colors.len() == width × height`. It MUST compute these without overflow or panic for any `i32` inputs. If any check fails it MUST send no bytes at all, including window programming, and leave controller state unchanged, so `DisplayDriver::flush` returns with no effect. The driver MUST provide an additive inherent fallible entry point, `try_flush(area, colors) -> Result<(), DisplayError>`, which performs the whole flush (guards, window programming and chunked pixel transfer under INV-PANEL-1 to 3). It MUST return `DisplayError::OutOfBoundsError` for a bad window and `DisplayError::InvalidFormatError` for a pixel-count mismatch, and pass the first interface error through unchanged. `DisplayDriver::flush` MUST call `try_flush` and discard its result, so the two produce the same bytes on the bus (`PCDN-PANEL-00-008`). The driver MUST NOT report errors by logging (INV-PANEL-7). This corrects ERRATA-004 and gives ERRATA-003's transport errors a caller-visible path.

## §7 Initialization and API Surface [Normative]

- **INV-PANEL-5 — Parameterized init sequence.** The driver MUST provide an additive `init` that takes a caller-supplied millisecond delay callback and one init configuration value (`PCDN-PANEL-00-010`). The configuration MUST be a small public struct that is `Copy`, whose fields are the inversion flag, the MADCTL parameter byte and the four delays below, and whose `Default` equals the fork's values listed below. `init` MUST NOT take the inversion flag or the MADCTL byte as positional arguments. New fields (for example offsets or rotation, NONGOAL-008) MAY be added later by a §15 amendment without changing `init`'s signature. The exact Rust names of the struct and its fields, and `init`'s argument order, are PANEL-01 implementation choices and are not frozen here. It MUST send, in this order:
  1. SWRESET (0x01), then a delay;
  2. SLPOUT (0x11), then a delay;
  3. COLMOD (0x3A) with parameter 0x55;
  4. MADCTL (0x36) with the caller's parameter byte;
  5. INVON (0x21) when inversion is requested, otherwise INVOFF (0x20);
  6. NORON (0x13), then a delay;
  7. DISPON (0x29), then a delay.

  Command and parameter bytes follow INV-PANEL-1. The default delays are the fork's values: 150, 120, 10 and 10 ms. They are kept, not derived here. `GATE-009` checks them against the datasheet minimums, and if a value is below its minimum, an amendment changes it. The other defaults are inversion on and MADCTL 0x00, which match the fork. The configuration's `Default` MUST equal all six of these values. `init` MUST NOT drive a hardware reset pin, backlight or panel offsets; the caller owns those. This corrects ERRATA-005.
- **INV-PANEL-6 — API preservation.** The following MUST stay as they are:
  - the name `St7789Display<SPI, DC>` and its generic bounds;
  - `new(spi, dc, width, height) -> Result<Self, DisplayError>`, which MUST still send no bytes;
  - the `DisplayDriver` impl, whose `screen()` returns `Screen::landscape(width, height)`;
  - the `rlvgl_platform::St7789Display` re-export behind feature `st7789` (`platform/src/lib.rs:155-156,260-261`);
  - the feature's composition (`platform/Cargo.toml:68`).

  Changes MUST be additive: `init` and its configuration struct (INV-PANEL-5), and `try_flush` (INV-PANEL-4). Nothing public may be removed or renamed.

**Registration policy.** The ST7789 command codes are mirrored from the datasheet, not owned here. The 640-byte chunk bound, the init order, the default delays and the default parameters are frozen by this document. Changing any of them is Standards Action, which needs a §15 amendment and the owner's go-ahead. PANEL defines no enum.

## §8 Crate and Example Boundary [Normative]

- **INV-PANEL-7 — No HAL dependency in the shared driver.** `platform/src/st7789.rs` MUST depend only on the `embedded-hal` 1.0 traits, `display-interface`/`display-interface-spi` 0.5 and existing `rlvgl-core`/`rlvgl-platform` items. It MUST NOT depend on esp-hal or any other target HAL, MUST NOT be gated on target architecture, and MUST NOT bring a new dependency (such as `log`) into `rlvgl-platform`. Any `platform/Cargo.toml` change goes through CRATES-CI (§10).
- **INV-PANEL-8 — Detached example.** `examples/esp32s3-st7789/` MUST be:
  - a detached example: its own empty `[workspace]` table, `publish = false`, and absent from the root `members` (`CLAUDE.md:286-292` precedent);
  - a consumer of `rlvgl-platform` by path with feature `st7789`;
  - built on esp-hal wiring that stays inside the example;
  - drawn through rlvgl's renderer and widgets rather than a hand-filled framebuffer;
  - *(added 0.5.0, ratified 2026-12-22, §15 0.6.0)* split into a scene module, which depends only on rlvgl crates and builds for the host, and the esp-hal wiring, which alone depends on esp-hal, so the scene can be tested on the host (`GATE-018`);
  - *(amended 0.7.0, ratified 2026-12-22 by the owner's answer, §15 0.7.0)* pinned to the esp-hal 1.3 family: esp-hal 1.3, esp-bootloader-esp-idf 0.7, esp-backtrace 0.21, esp-println 0.19 and esp-alloc 0.12, with `rust-version` 1.100. The example no longer matches `examples/esp32-devkits-r`, which already cannot build as shipped (`GATE-014`). *Superseded 0.7.0 text (ratified at 0.3.0):* "pinned to the same dependency versions as `examples/esp32-devkits-r/Cargo.toml:36-40`;"
  - *(added 0.7.0, ratified 2026-12-22 by the owner's answer, §15 0.7.0)* built from a committed `Cargo.lock`: the example carries the lockfile that built locally, and both the CI compile-proof job (`GATE-010`) and the host test step (`GATE-018`) build with `--locked`, so CI proves exactly what was built locally. The release tooling does not track this file, so it needs no receipt entry;
  - board-neutral at first: every pin is a named constant marked unverified (initially the fork's SCLK 12, MOSI 11, CS 10, DC 9, RST 8), and no chipdb board YAML is added (`PCDN-PANEL-00-006`).

  Before `GATE-011`, the example MUST be bound to the Waveshare ESP32-S3-LCD-1.54, a buyable 240×240 ST7789 board, with its pin constants taken from that board's own documentation, not from the fork. That pinout has not yet been compared with GPIO 8–12. *Recorded 0.5.0, ratified 2026-12-22, §15 0.6.0:* by the owner's answer "No board yet" (2026-12-22), the example ships in v0.2.11 board-neutral, as the bullet above requires, with the fork's pins as named constants marked unverified. The Waveshare binding rule in this paragraph is unchanged; it applies before `GATE-011`, which is not a v0.2.11 gate (§14). Adding the example MUST NOT change the root manifest. *Clarified 0.5.0, ratified 2026-12-22, §15 0.6.0:* this means PANEL-02 MUST NOT change the root workspace's `members` or `exclude` lists. The root `rlvgl` version bump for v0.2.11 is a CRATES-CI allocation (§0, `GATE-017`), not a PANEL change, and does not breach this clause. `PCDN-PANEL-00-011` may replace or supplement this example with the device-support crate `rlvgl-maxi-tools`, which the fork author maintains outside this repository. The owner has given that direction and, on 2026-12-22, resolved its sub-points: the fork author publishes the crate; rlvgl promises nothing about it beyond semver; and rlvgl's docs list and link to it once it is published (`GATE-016`). Those answers do not by themselves shrink PANEL-02, so this invariant stands as written. If a later decision shrinks PANEL-02 to a board-neutral example or a pointer to `rlvgl-maxi-tools`, this invariant is amended before PANEL-02 starts. *Recorded 0.5.0:* on 2026-12-22 the owner chose "Example, as ratified (Recommended)", so PANEL-02 is not shrunk and the `rlvgl-maxi-tools` offer stands unchanged.
- **INV-PANEL-9 — Input stub excluded.** PANEL MUST NOT take the fork's `Esp32s3Input` no-op, and MUST NOT add an `InputDevice` implementation. Input belongs to the INPUT family.

**Traceability.** Implementation is MANUAL against this contract, which is ratified. These terms are as defined by SBC §7, used without modification. No existing code is declared VALIDATED.

## §9 Intake Provenance and Evidence Boundary [Normative]

**Provenance.** The source is the fork maxi-tools/rlvgl, crate `platform-esp32s3/`, written by Maxi Boch (GitHub `maxiboch`). It has seven commits on fork `main`. Six are from 2026-05-13: `c3270cf` (ST7789 SPI DMA driver and `aibi_face_demo`), `14b0baa` (init, address-as-data, static framebuffer), `5c69aa2` (port to the esp-hal 0.22 builder API), `adc7bbb` (excluded from the host default members; pixel-count guard in flush), and `bca56c2` and `586c590` (cfg gate and formatting). The seventh is `b47c653` from 2026-08-15 (fork PR #6, which target-gates the dev-dependencies and the example). The root-manifest commits are `bca56c2` and `adc7bbb`. The crate declares `MIT OR Apache-2.0`, and the fork's root LICENSE is the SoftOboros MIT license. rlvgl takes the code under its MIT election. The fork files have no headers. This record comes from the intake evaluation (`outputs/rlvgl-esp32s3-eval/REPORT.md` in the parent workspace). The SHAs come from a read-only fetch of maxi-tools/rlvgl on 2026-12-21.

| Fork piece | Disposition |
| --- | --- |
| `set_window` D/C framing | Adapted into INV-PANEL-1 |
| RGB565 packing, big-endian | Adapted into INV-PANEL-2 |
| 640-byte chunked flush | Adapted into INV-PANEL-3, with stop-on-first-error kept and `log` dropped |
| Bounds and pixel-count guards | Adapted into INV-PANEL-4: all checks now run before any window programming (the fork programs the window before checking the count) and the bounds error is `OutOfBoundsError` |
| `init` sequence | Adapted into INV-PANEL-5: INVON and MADCTL become parameters, with the fork's values as defaults |
| `Esp32s3Display` name, `new() -> Self` | Not taken (INV-PANEL-6 keeps `St7789Display`, `new() -> Result`) |
| `xtensa` cfg gate, target-gated manifest, `log` dependency | Not taken (INV-PANEL-7) |
| `Esp32s3Input` stub | Not taken (INV-PANEL-9) |
| `examples/aibi_face_demo.rs` (esp-hal 0.22) | Rewritten as PANEL-02 on the esp-hal 1.3 pins of INV-PANEL-8 (amended 0.7.0, ratified 2026-12-22, §15 0.7.0; the 0.3.0 text said "on the esp-hal 1.0 pins"); only the pin assignment (SCLK 12, MOSI 11, CS 10, DC 9, RST 8) and the 40 MHz Mode 0 bus are carried over, as unverified board facts |
| The fork crate as a workspace member | Not taken |

- **INV-PANEL-10 — Attributed intake under MIT.** Code adapted from the fork MUST be attributed to its author in two places (`PCDN-PANEL-00-001`):
  - each commit that lands adapted code MUST be authored by rlvgl and carry a `Co-authored-by:` trailer naming the fork author, Maxi Boch, with the identity used on the fork commits; the commit MUST NOT set `--author` to the fork author, because the adaptation is rlvgl's;
  - every file that adapted code touches or adds MUST carry a descriptive header (`AGENTS.md:89`) with a provenance line naming the fork, the fork crate and its author.

  *Added 0.5.0, ratified 2026-12-22, §15 0.6.0:* the PANEL-02 commit that adds `examples/esp32s3-st7789/` counts as landing adapted code, because its pin constants and bus settings come from the fork's `aibi_face_demo` (§9). It MUST carry the trailer above, and each example file that holds those values MUST carry the provenance line. It MUST reach `main` with the trailer intact, through the merge commit of the v0.2.11 pull request (`GATE-017`).

  A NOTICES.md contributions entry is optional and not required by this invariant. The code MUST land under rlvgl's MIT license, by rlvgl's election under the fork crate's declared `MIT OR Apache-2.0` (`PCDN-PANEL-00-002`). The owner may ask the fork author to confirm the MIT election as a courtesy. That contact is the owner's to make, and no PANEL phase waits for a reply. No fork file is taken verbatim as a crate.
- **INV-PANEL-11 — Evidence boundary.** A host wire test is evidence of byte framing only. PANEL documents, errata entries, BACKEND-ARCHITECTURE §G rows and TEST-STRATEGY rows MUST NOT record a panel as lit, a color as correct on glass, or a throughput figure unless a bench round on a named physical board and panel recorded it. An Xtensa build result MUST come from an actual build. An ESP32-S3 bench round does not satisfy TEST-STRATEGY T-06, which stays STM32H7-scoped (NUCLEO). An ESP32-S3 ST7789 hardware result belongs in a separate smoke row, proposed to TEST-STRATEGY (`GATE-015`). BACKEND-ARCHITECTURE §G row 1 MUST NOT be ticked on PANEL evidence before `GATE-011` passes (`PCDN-PANEL-00-009`). This revision of PANEL edits neither document. *Added 0.5.0, ratified 2026-12-22, §15 0.6.0:* the same limit binds release notes for a release that carries PANEL work: they MUST NOT record a panel as lit, a color as correct on glass, a throughput figure or a supported board unless a bench round recorded it.

## §10 Reconciliation [Normative]

| Boundary | Relationship | Upstream authority | Local representation | Mutation rights | Divergence policy | Downstream consumers | Conformance test owner |
| --- | --- | --- | --- | --- | --- | --- | --- |
| ST7789 instruction set and framing | mirror | Sitronix ST7789 datasheet (revision pinned at `GATE-009`) | Command constants and sequence in `st7789.rs` | None | The datasheet wins; a driver deviation is a PANEL errata | `St7789Display`, PANEL-02 example | PANEL: host wire test (`GATE-006`), datasheet check (`GATE-009`) |
| maxi-tools/rlvgl fork driver | adapt | maxi-tools/rlvgl `platform-esp32s3/` (Maxi Boch) | Logic folded into `St7789Display` per §9 | rlvgl owns the adapted result; no rights over the fork | PANEL-00 wins; no sync back to or from the fork | `rlvgl-platform` users with `st7789` | PANEL (`GATE-006`) |
| `display-interface` / `display-interface-spi` 0.5, `embedded-hal` 1.0 | compose | Their crates' authors | Trait bounds and transport calls | None. Version pins belong to CRATES-CI | Upstream semantics win, notably `send_commands` driving D/C low for every byte (the root cause of ERRATA-001) | `St7789Display` | Upstream crates; PANEL tests only the driver's use |
| `DisplayDriver` trait | compose | `rlvgl-platform` (`platform/src/display.rs`) | Implemented, not changed | None from PANEL | Trait unchanged; additions are inherent methods | Renderers and apps | Existing platform tests; PANEL `GATE-006` for this impl |
| esp-hal 1.3 (`unstable`) and the Espressif stack *(row amended 0.7.0, ratified 2026-12-22, §15 0.7.0; the 0.3.0 row named esp-hal 1.0)* | compose | Espressif esp-hal crates | Example-only wiring (INV-PANEL-7, INV-PANEL-8) | None | Example pins are the esp-hal 1.3 family of INV-PANEL-8, resolved through the example's committed `Cargo.lock`; moving them is a PANEL amendment, and the lockfile moves with them. *Superseded 0.7.0 text:* "Example pins follow `examples/esp32-devkits-r`; moving off them is a separate decision" | PANEL-02 example | PANEL (`GATE-010`, `GATE-011`; `GATE-018` for the HAL-free scene, added 0.5.0, ratified 2026-12-22, §15 0.6.0) |
| Espressif Xtensa Rust toolchain (`esp`) and the `esp-rs/xtensa-toolchain` GitHub action *(row added 0.5.0, ratified 2026-12-22, §15 0.6.0)* | compose | esp-rs (Espressif's Rust toolchain and its installer action) | The Xtensa Rust version and action release tag named in `GATE-010` | None. The pins in `.github/workflows/ci.yml` belong to CRATES-CI | Upstream wins; moving either pin is a CRATES-CI change, and PANEL's `GATE-010` text is amended to match | The PANEL-02 build job | CRATES-CI (the job); PANEL (`GATE-010`) |
| CRATES-CI publishing boundary | compose | CRATES-CI-00 §5, §15 (`docs/crates-ci/`) | PANEL names obligations only | None. PANEL writes no CRATES-CI §15 block and no `.github/workflows/ci.yml` step | CRATES-CI wins; each platform version, receipt and CI step change is its own CRATES-CI amendment | Release, Gate P, CI | CRATES-CI (Gate P; receipt checks in `scripts/crates_ci_package.py`) |
| BACKEND-ARCHITECTURE §G and TEST-STRATEGY T-06 | derive | `docs/rendering/BACKEND-ARCHITECTURE.md:85-90`, `docs/TEST-STRATEGY.md:17` (legacy planning docs) | PANEL scope comes from §G rows 1–2 | PANEL MUST NOT tick either. §G row 1 is ticked only after `GATE-011`; an ESP32-S3 smoke row is proposed separately (`GATE-015`, INV-PANEL-11) | Those docs keep their own checkmarks; T-06 stays STM32H7-scoped | Roadmap readers | Owner (human-verified rows) |
| INPUT family (`InputDevice`) | compose | INPUT-00 (`docs/concepts/INPUT-00-CONCEPTS.md`) | Nothing added | None | Not touched (INV-PANEL-9) | — | INPUT |
| ESP board data (chipdb) | compose | CHIPS-ESP (`chipdb/rlvgl-chips-esp/`) | Nothing until a board is identified | None from PANEL | A board YAML is a CHIPS-ESP change, made only once the physical board is identified (INV-PANEL-8, `PCDN-PANEL-00-006`) | Creator/BSP users | CHIPS-ESP |
| SBC discipline | compose | Pinned SBC and Addenda B/C/D | This instance, the registry row and the compatibility map row | Local operational mapping only | Parent authority wins | Reviewers; spec index | Local spec-index tests |

## §11 Non-Goals

1. **NONGOAL-001 — DMA flush path.** BACKEND-ARCHITECTURE §G row 2, async or double-buffered transfer, belongs to a future PANEL phase with its own concepts doc. The fork's blocking `SpiDmaBus` use does not close it.
2. **NONGOAL-002 — Other panel controllers.** Further SPI controllers need their own phase admission under this family.
3. **NONGOAL-003 — Touch and input.** Owned by INPUT. The fork's input stub is dropped (INV-PANEL-9).
4. **NONGOAL-004 — Closing T-06 on STM32H7.** T-06 stays owned by TEST-STRATEGY and needs STM32H7 hardware. PANEL does not claim it (INV-PANEL-11, `PCDN-PANEL-00-009`).
5. **NONGOAL-005 — A chipdb board YAML now.** It waits until the physical board is identified. That is CHIPS-ESP's change, made once the board is in hand (INV-PANEL-8).
6. **NONGOAL-006 — Fork CI/CD.** The fork's workflows and build configuration are not taken. By the owner's framing, CI/CD from forks stays out of intake.
7. **NONGOAL-007 — Editing the 0.3.0 candidate.** PANEL does not edit the unreleased 0.3.0 candidate, its release record, or the CRATES-CI amendments on it. The fix lands on `main` through the v0.2.10 patch release (`GATE-012`), and the candidate receives it when it rebases onto `main` (owner direction 2026-12-22). *Superseded 0.2.0 text, titled "Riding 0.3.0":* "Nothing here changes the 0.3.0 candidate, its release record, or CRATES-CI's current amendments (owner direction 2026-12-21)."
8. **NONGOAL-008 — Rotation, panel offsets, backlight and hardware reset.** These stay caller-owned until a later phase admits them.
9. **NONGOAL-009 — The `examples/esp32-devkits-r` workspace defect.** It is noted, but it is not fixed under PANEL. It is filed in CRATES-CI's errata log, which owns the workspace and manifest boundary (`PCDN-PANEL-00-007`, `GATE-014`).

## §12 Acceptance

### Document acceptance

- [x] `GATE-001` — The PANEL prefix is registered in `docs/spec-index/PREFIX-REGISTRY.md` with a family row in `docs/spec-index/SBC-COMPATIBILITY.md`, in the same change as this document, by owner direction of 2026-12-21. The prefix collides with no registered prefix or historical alias.
- [x] `GATE-002` — The family errata log is activated from the pinned SBC template before any PANEL behavior change; ERRATA-001 through ERRATA-005 are diagnosed (🟡).
- [x] `GATE-003` — §0, §3/§4, §10 and §15 assign authority, map sources, reconcile adjacent authorities and record the draft.
- [x] `GATE-004` — Owner ratification recorded as a dated §15 entry. Met 2026-12-22: owner "Ratify" for revision 0.3.0, recorded in §15 0.4.0.
- [x] `GATE-005` — Each `PCDN-PANEL-00-NNN` below is resolved or explicitly deferred by the owner. Status 2026-12-21: `-001` to `-010` are resolved (owner: "Accept all"). `-011` has owner direction (crate `rlvgl-maxi-tools`) but three sub-points are open, so this gate stays open. Status 2026-12-22: met. `-011`'s three sub-points are resolved by the owner's answers (§12). `-005` stays resolved and is superseded by the owner's timing decision; the v0.2.10 version number it leaves behind is CRATES-CI's to allocate under its own PCDN (`GATE-008`), not a PANEL PCDN. No PANEL PCDN row is open.

### Implementation obligations — open at ratification

- [x] `GATE-006` — A host wire test for `St7789Display` asserts the exact D/C-tagged stream for INV-PANEL-1, the INV-PANEL-2 reference vectors, the INV-PANEL-3 transaction count and stop-on-error, empty output for every INV-PANEL-4 rejection, and the INV-PANEL-5 init stream with its delay requests. It needs a recorded negative control: neutralize each fix, see the test go red, restore, see it go green, and report the split. It must also show that it runs with `st7789` enabled (more than zero assertions executed), since the workspace test step (`.github/workflows/ci.yml:94`) runs without the feature and would pass vacuously. Met 2026-12-22 by `052bdaa` (PANEL-01a), `platform/tests/st7789_wire.rs`: 12 tests run and pass with `--features st7789`, and the same command without the feature runs 0. Nine negative controls, each neutralizing one fix alone (ERRATA-001; ERRATA-002; ERRATA-003 chunking and stop-on-error; ERRATA-004 bounds, pixel count and `flush`/`try_flush` parity; ERRATA-005 init and inversion), each turned the test red, and the restored file, byte-identical to the original, is green. Evidence: `outputs/rlvgl-panel01/logs/` in the parent workspace. This is host wire evidence only (INV-PANEL-11).
- [x] `GATE-007` — An explicit CI step, `cargo test -p rlvgl-platform --features st7789 --test <name>` (the test name is a PANEL-01 choice, e.g. `st7789_wire`), added to `.github/workflows/ci.yml` through a CRATES-CI §15 amendment (`PCDN-PANEL-00-003`). Main has no `scripts/ci_lanes.json` lane registry and no CRATES-CI §5 item 7; both exist only on the unreleased 0.3.0 candidate, where this gate was first drafted. Relying on the workspace test step is not allowed: `cargo test --workspace` (`.github/workflows/ci.yml:94`) does not enable `st7789`, because no workspace member turns it on, so the test would compile out and pass vacuously. Met 2026-12-22: CRATES-CI §15 amendment 0.1.42 (PCDN-49) admits the exact step `cargo test -p rlvgl-platform --features st7789 --test st7789_wire --target x86_64-unknown-linux-gnu --verbose` in the `build` job of `.github/workflows/ci.yml`, right after the workspace test step. It runs in CI once the `v0.2.10` pull request opens (`GATE-012`). Status 2026-12-23 (0.7.2): on the 0.3.0 line the same command is lane unit `platform-st7789-wire` of job `build` in `scripts/ci_lanes.json`, run on both the stable and the nightly lane instead of as a step of its own (CRATES-CI §15 0.1.46, ratified in 0.1.47; `dd4d1c2`). No hosted CI run of that line exists yet.
- [x] `GATE-008` — A CRATES-CI §15 amendment for the v0.2.10 patch release, landed first in CRATES-CI-00 under an owner-accepted PCDN there, that allocates the release's versions, including `rlvgl-platform`'s. PANEL names this obligation; CRATES-CI allocates. The expected `rlvgl-platform` number is 0.2.8 (bug fixes plus additive API, compatible within 0.2), pending that amendment; it is the lead's working assumption, as is root `rlvgl` 0.2.10, and neither is an owner-accepted allocation. *Superseded 2026-12-22:* the 0.2.0 text allocated "`rlvgl-platform` 0.3.1 as its post-0.3.0 version (bug fixes plus additive API, compatible within 0.3; `PCDN-PANEL-00-005`)". The amendment covers:
  - any `rust-version` declaration. On main, `platform/Cargo.toml` declares no `rust-version` and no declared-floor rule exists; the `1.88` floor, its AGENTS.md rule, PCDN-48 and `scripts/msrv_floor_pending.json` exist only on the unreleased 0.3.0 candidate. Whether the new version declares a floor is that amendment's decision;
  - receipt-hash replacements computed by the repository's own tooling and never hand-written;
  - any targets-row change.

  Met 2026-12-22: CRATES-CI §15 amendment 0.1.42 (PCDN-49), landed first on the release branch, allocates `rlvgl-platform` 0.2.7 → 0.2.8 and root `rlvgl` 0.2.9 → 0.2.10 with its `rlvgl-platform` requirement raised to "0.2.8" (owner: "Accept as proposed (Recommended)"). `platform/Cargo.toml` declares no `rust-version`. The receipt replacements are SHA-256 of the committed bytes, checked by the receipt validator, and the targets row adds `platform/tests/st7789_wire.rs`.
- [ ] `GATE-009` — The init sequence, its default delays and the framing are checked against a pinned ST7789 datasheet revision. The check cites section numbers, and the datasheet is filed.
- [x] `GATE-010` — *Obligation replaced 0.5.0, ratified 2026-12-22, §15 0.6.0. The superseded text at the end of this item is kept for the record and is no longer normative.* `examples/esp32s3-st7789/` builds in CI. The build is a job in `.github/workflows/ci.yml` on a GitHub-hosted runner, not in the `docker.io/iraa/rlvgl` container image. The job installs the toolchain with the `esp-rs/xtensa-toolchain` action pinned to a release tag (the latest on 2026-12-22 is `v1.7.0`), with `buildtargets` including `esp32s3` and `version` pinned to the Xtensa Rust version used for the local build, `1.100.0.0`, so local and CI builds use the same compiler. The job MUST build the example in release mode with the example directory as the working directory. *Added 0.7.0, ratified 2026-12-22, §15 0.7.0:* it MUST build with `--locked` against the example's committed `Cargo.lock` (INV-PANEL-8). Cargo reads `.cargo/config.toml` and `rust-toolchain.toml` from the working directory upward, not from `--manifest-path`, so a build run from the repository root would miss the example's own target and `build-std` settings. A build run inside the example directory also merges the repository root's `.cargo/config.toml`, which on `main` at `5cb05cc` holds only sections for other targets (`thumbv7em-none-eabihf`, `armv7-unknown-linux-gnueabihf`); the example's settings MUST hold after that merge. The exact command and action inputs are to be verified when the example exists; a local build with the same toolchain is recorded first, and the CI result comes from an actual build (INV-PANEL-11). The job is a CI change and needs a CRATES-CI §15 admission, as `GATE-007` and `GATE-008` did for PANEL-01 (§10); PANEL writes no `ci.yml` step. `examples/esp32-devkits-r`, the first Xtensa example, is out of this job for v0.2.11, because it cannot build as shipped (`GATE-014`); adding it is a later change, after CRATES-CI fixes that defect. Met when the job passes on the v0.2.11 pull request (`GATE-017`). Status 2026-12-22 (0.7.1): the local half is recorded. CRATES-CI §15 amendment 0.1.43 (PCDN-50) admits the job, and `a4a5fef` adds it; `cargo build --release --locked` in the example directory with Xtensa Rust `1.100.0.0`, from a clean target directory, links the firmware (text 103777, data 1992, bss 405560). The gate stays open until the job passes in CI on the pull request. Met 2026-12-23: pull request SoftOboros/rlvgl#234 (`v0.2.11` → `main`), head `1374115`, passed CI run 51197989665, whose job `esp32s3-st7789` succeeded, its step "ESP32-S3 ST7789 example (Xtensa compile proof)" included. This is a compile proof only. Status 2026-12-23 (0.7.2): on the 0.3.0 line the job is unchanged and is recorded as a vendor-toolchain job in `scripts/ci_lanes.json` (CRATES-CI §15 0.1.46, ratified in 0.1.47; `dd4d1c2`). *Superseded 0.4.1 text (ratified at 0.3.0; superseded by the ratification of 0.5.0, §15 0.6.0):* "`cargo +esp build --manifest-path examples/esp32s3-st7789/Cargo.toml` succeeds, with its output kept. It is verified runbook-only: the build is a step of the pre-publish runbook (the detached-example `--manifest-path` precedent, `CLAUDE.md:286-292`) and is recorded as an obligation, not as a CI step (`PCDN-PANEL-00-004`). The choice is revisited if a second Xtensa example arrives. This can only run after the owner approves an `esp` toolchain install. None exists in WSL or on docker-vm."
- [ ] `GATE-011` — A bench round on a named physical board and panel before any hardware claim (INV-PANEL-11). Its result goes into the errata verification and §15.
- [x] `GATE-012` — PANEL-01 lands through the v0.2.10 patch-branch route, the procedure v0.2.9 used: a `v0.2.10` branch cut from `main`; the `GATE-008` amendment, the `GATE-007` CI step and the PANEL-01 change committed on it; and a pull request from `v0.2.10` into `main`, on which CI gates the change. Tagging and publication follow CRATES-CI's existing route (§10). No PANEL-01 change reaches `main` or the 0.3.0 candidate another way (NONGOAL-007). *Superseded 2026-12-22, 0.2.0 text:* "0.3.0 is published before any PANEL-01 change lands on a release line." Status 2026-12-22: open. The amendment, the driver fix and the CI step are committed on a local release-preparation branch; the gate is met only when the pull request from `v0.2.10` into `main` merges with CI green. Met 2026-12-22: pull request SoftOboros/rlvgl#233 (`v0.2.10` → `main`) passed CI run 51090881379, creator-e2e run 51090881369, and crates-ci (Gate P) pull_request run 51090881459 and push run 51090530386, all `success`, on head `b448359`. The owner merged it as a merge commit, `5cb05cc1086ea01cb190caa99df52b5695345fd7`, at 2026-12-22T21:09:03Z. GitHub shows `maxiboch` as an author of `052bdaa` (INV-PANEL-10). The owner published the GitHub release; its tag as published is `v.0.2.10`, at `5cb05cc`. Publication to crates.io is not recorded here.
- [x] `GATE-013` — `scripts/pre-commit.sh` passes for the PANEL-01 and PANEL-02 changes. Status 2026-12-22: open. It has not been run for PANEL-01: the WSL environment lacks `libudev-dev` and `arm-none-eabi-gcc`, which its workspace and embedded steps need. Status 2026-12-22 (0.5.0): met for PANEL-01 on hosted evidence; open for PANEL-02. In `.github/workflows/gate-p-shards.yml`, the `precommit` job checks out the frozen source and runs `cargo fmt --all -- --check` and `bash scripts/pre-commit.sh` (lines 59-63) in the `docker.io/iraa/rlvgl` image, and the final `gate-p` job fails unless `needs.precommit.result` is `success` (lines 372-379). `pre-commit.sh` has no skip path. Gate P succeeded on pull_request run 51090881459 and push run 51090530386 for the v0.2.10 pull request. The lead read the job results from GitHub on 2026-12-22: `gate-p / precommit` was `success` in both runs. The PANEL-02 half is met the same way when Gate P passes on the v0.2.11 pull request (`GATE-017`). Status 2026-12-22 (0.7.1): still open; `scripts/pre-commit.sh` was not run locally for PANEL-02, because the WSL environment lacks `libudev-dev` and `arm-none-eabi-gcc`. `pre-commit.sh` does not build the detached example, so for PANEL-02 it is evidence about the workspace only; `GATE-010` and `GATE-018` cover the example. Met 2026-12-23: pull request SoftOboros/rlvgl#234 (`v0.2.11` → `main`), head `1374115`, passed Gate P pull_request run 51197989748 and push run 51197837731, with `gate-p / precommit` `success` in both. That meets the PANEL-02 half; the PANEL-01 half was met on 2026-12-22.
- [ ] `GATE-014` — The `examples/esp32-devkits-r` workspace defect (no `[workspace]` table, not in `members` or `exclude`; it cannot build as shipped) is filed as an entry in CRATES-CI's errata log (`docs/crates-ci/ERRATA.md`), in a separate CRATES-CI change (`PCDN-PANEL-00-007`). PANEL writes no entry there and no PANEL errata for it.
- [ ] `GATE-015` — A separate ESP32-S3 ST7789 smoke row is proposed to TEST-STRATEGY in a change of its own, leaving T-06 STM32H7-scoped, and BACKEND-ARCHITECTURE §G row 1 is ticked only after `GATE-011` passes (`PCDN-PANEL-00-009`, INV-PANEL-11).
- [ ] `GATE-016` — A short community crates page in rlvgl's docs lists endorsed crates named `rlvgl-…` that live outside this repository (`PCDN-PANEL-00-011`). It lists `rlvgl-maxi-tools` first and links to it, but only once a version of it is published on crates.io: no placeholder entry, and rlvgl does not register or reserve the name. The page states that each listed crate declares the `rlvgl-platform` versions it needs, that rlvgl promises nothing about it beyond semver, and that rlvgl makes no claim on the `rlvgl-` prefix. PANEL-02 owns this obligation; the page's path is a PANEL-02 choice. If the page or a link to it goes into a file that a published crate packages, such as a crate README, that change also needs a CRATES-CI admission (§10).
- [x] `GATE-017` — *Added 0.5.0, ratified 2026-12-22, §15 0.6.0.* PANEL-02 lands through the v0.2.11 patch-branch route, the procedure of `GATE-012`: a `v0.2.11` branch cut from `main`; on it, the CRATES-CI amendment or amendments that allocate root `rlvgl` 0.2.11 and admit the CI steps of `GATE-010` and `GATE-018` (owed by CRATES-CI, expected as PCDN-50 and §15 amendment 0.1.43, and not written by PANEL), then the PANEL-02 change; and a pull request from `v0.2.11` into `main`, on which CI gates the change. The pull request MUST land as a merge commit, not a squash or rebase, so that the commit adding the example reaches `main` with its `Co-authored-by:` trailer for the fork author (INV-PANEL-10; owner: "retaining contribution via merge commit"). Tagging and publication follow CRATES-CI's existing route (§10). No PANEL-02 change reaches `main` or the 0.3.0 candidate another way (NONGOAL-007). Met when that pull request merges with CI green. Met 2026-12-23: pull request SoftOboros/rlvgl#234 (`v0.2.11` → `main`), head `1374115`, passed CI run 51197989665, creator-e2e run 51197989834, and crates-ci (Gate P) pull_request run 51197989748 and push run 51197837731, all `success`. It was merged as a merge commit, `87d6a1f38d87106d31cd10c8e8ac3126f37b6671`, at 2026-12-23T12:29:18Z. `c688989`, the commit that adds the example, is in `main`'s history with its `Co-authored-by:` trailer for the fork author. Publication to crates.io is not recorded here.
- [x] `GATE-018` — *Added 0.5.0, ratified 2026-12-22, §15 0.6.0.* A host test covers the example's scene module (INV-PANEL-8). It renders the scene through rlvgl's renderer and widgets, flushes it through `St7789Display` over a mock bus, and asserts the window framing for the full panel (CASET 0 to width − 1, RASET 0 to height − 1, then RAMWR, under INV-PANEL-1) and a pixel byte count of width × height × 2 for the example's panel dimensions. It runs in CI's host job, the `build` job of `.github/workflows/ci.yml`, as an explicit step admitted by CRATES-CI, as `GATE-007` was. *Added 0.7.0, ratified 2026-12-22, §15 0.7.0:* the step MUST build with `--locked` against the example's committed `Cargo.lock` (INV-PANEL-8). It must show that it runs (more than zero assertions executed), as `GATE-006` required. It needs at least one recorded negative control: neutralize the behavior under test, see the test go red, restore, see it go green, and report the split. Where the test lives and how the host job reaches it are PANEL-02 choices, bounded by INV-PANEL-8 (the root `members` and `exclude` lists stay unchanged) and by the configuration-discovery constraint in `GATE-010`; a change to a published crate's manifest needs CRATES-CI. Evidence boundary (INV-PANEL-11): this is host byte evidence only. It shows that the scene reaches the bus as correctly framed bytes of the right count, and nothing about a panel, colors on glass or throughput. Status 2026-12-22 (0.7.1): the local half is recorded. `c688989` (PANEL-02a) adds `examples/esp32s3-st7789/tests/scene_wire.rs`: 4 tests run and pass with `cargo test --manifest-path examples/esp32s3-st7789/Cargo.toml --target x86_64-unknown-linux-gnu --locked`. Five negative controls in `src/scene.rs` (skip one band's flush; draw no widget; skip the label; clip every draw to the band's first row; ignore a flush error) each turned it red, and the restored file, byte-identical, is green. CRATES-CI §15 amendment 0.1.43 admits the `build`-job step, and `a4a5fef` adds it. The gate stays open until that step passes in CI on the pull request. Evidence: `outputs/rlvgl-v0211-prep/logs/s3/` and `logs/ctl/` in the parent workspace. Met 2026-12-23: pull request SoftOboros/rlvgl#234 (`v0.2.11` → `main`), head `1374115`, passed CI run 51197989665, whose job `build` succeeded, its step "ESP32-S3 ST7789 example host scene test" included. This is host byte evidence only. Status 2026-12-23 (0.7.2): on the 0.3.0 line the same command is lane unit `esp32s3-st7789-scene` of job `build` in `scripts/ci_lanes.json`, run on both the stable and the nightly lane instead of as a step of its own (CRATES-CI §15 0.1.46, ratified in 0.1.47; `dd4d1c2`). No hosted CI run of that line exists yet.

### Toolchain precondition (recorded 0.5.0)

On the owner's approval ("Install in WSL (Recommended)", 2026-12-22), the `esp` toolchain was installed in WSL (Ubuntu, default rustup home `/root/.rustup`) with `espup` 0.19.0, by `espup install --targets esp32s3,esp32`. It provides Xtensa Rust `1.100.0.0` (`rustc 1.100.0-nightly (860c29730 2026-11-16)`) and GCC `xtensa-esp-elf` `esp-16.1.0_20260609`, with the export file `/root/export-esp.sh`. Logs: `outputs/rlvgl-v0211-prep/logs/espup-phase1.log` and `espup-phase2.log` in the parent workspace. This install meets no gate by itself: no example had been built with it when this was recorded. It removes the toolchain-approval precondition of the superseded `GATE-010` text.

These are implementation obligations, not prerequisites for recording the owner-accepted specification. No test, build, bench or phase success is fabricated.

### Owner decisions

On 2026-12-21 the owner was asked "Take the other ten PANEL-00 decisions on my recommended answers?" and answered "Accept all". That resolves `PCDN-PANEL-00-001` to `-010` on the leans shown, which revision 0.2.0 writes into the invariants and gates. It is not ratification (`GATE-004`). Rows are never removed.

On 2026-12-22 the owner resolved `PCDN-PANEL-00-011`'s three open sub-points by answering three questions from the lead, and gave the timing direction in §0, which supersedes `PCDN-PANEL-00-005`. Revision 0.3.0 records both. Neither is ratification.

Later on 2026-12-22, after v0.2.10 merged, the owner revisited `PCDN-PANEL-00-004` by asking for the Xtensa toolchain in the pipeline with "at least compile proof", and confirmed `PCDN-PANEL-00-011`'s scope by choosing "Example, as ratified (Recommended)" (§0). Revision 0.5.0 annotates both rows. The annotations are drafted and unratified. *Ratified 2026-12-22 (§15 0.6.0): the owner answered "Ratify" to revision 0.5.0, so both annotations are normative.*

| PCDN | Question | Options | Lean / resolution |
| --- | --- | --- | --- |
| `PCDN-PANEL-00-001` | How the fork author is attributed | (a) commit with `--author` set to the fork author; (b) an rlvgl-authored commit with a `Co-authored-by:` trailer for the fork author, plus a provenance line in the header; (c) header provenance line only; (d) any of these plus a NOTICES.md contributions entry | **Resolved 2026-12-21 (owner: "Accept all").** (b). The code is adapted rather than cherry-picked, so (a) would credit the author with the adaptation. A NOTICES entry is optional; NOTICES.md:102-118 covers vendor data only. |
| `PCDN-PANEL-00-002` | Whether to ask the fork author to confirm MIT | (a) proceed on the declared `MIT OR Apache-2.0` and elect MIT; (b) the owner asks, and PANEL-01 is blocked until the author replies; (c) the owner asks as a courtesy without blocking | **Resolved 2026-12-21 (owner: "Accept all").** (c). The dual license already allows the MIT election. Any contact is the owner's to make. |
| `PCDN-PANEL-00-003` | CI placement of the host wire test | (a) an explicit intersection unit, e.g. `cargo test -p rlvgl-platform --features st7789 --test st7789_wire` (Expert Review under §5 item 7); (b) rely on `host-test`; (c) a feature-enabled call inside an existing unit | **Resolved 2026-12-21 (owner: "Accept all").** (a). `host-test` does not enable `st7789` (`scripts/ci_lanes.json:30-44`; no workspace member turns it on), so (b) would compile the test out and pass vacuously. *Citation corrected 2026-12-22 (§15 0.2.1): `scripts/ci_lanes.json` and §5 item 7 exist only on the 0.3.0 candidate; on main the equivalent is the workspace test step `cargo test --workspace` (`.github/workflows/ci.yml:94`), which also does not enable `st7789`, and (a) becomes a step added to `ci.yml` by CRATES-CI amendment.* |
| `PCDN-PANEL-00-004` | Verification lane for the Xtensa example | (a) a new esp-toolchain lane through a CRATES-CI §5 item 7 amendment; (b) runbook-only verification (`--manifest-path` build in the pre-publish runbook, the detached-example precedent), recorded as an obligation rather than a lane; (c) defer the example until a toolchain is approved | **Resolved 2026-12-21 (owner: "Accept all").** (b), revisited if a second Xtensa example arrives. The `ci_lanes.json` schema has no non-CI category, and an esp lane needs builder images that do not exist. *Citation corrected 2026-12-22 (§15 0.2.1): `scripts/ci_lanes.json` exists only on the 0.3.0 candidate; on main, CI is the steps in `.github/workflows/ci.yml`, and the resolution (b) is unchanged.* **Revisited 2026-12-22 (§15 0.5.0, drafted, unratified).** The revisit condition is met: `examples/esp32-devkits-r` is the first Xtensa example and `examples/esp32s3-st7789` the second. The owner's words: "we will also need the extensa chain in the pipeline for this, right?  Along with some tests?" and "or at least compile proof ...", then, on ordering against a wider CI image refresh, "S3 first, refresh second (Recommended)". New resolution: a CI compile-proof job in `.github/workflows/ci.yml` on a GitHub-hosted runner, with the toolchain installed by `esp-rs/xtensa-toolchain` pinned to a release tag and the Xtensa Rust version pinned to the local one, admitted by CRATES-CI amendment (`GATE-010`). This is option (a) in substance, without a builder image; a later, separate CI refresh outside PANEL may move the job into the builder image. Until ratified, (b) stays the resolution. **Ratified 2026-12-22 (§15 0.6.0):** the owner answered "Ratify" to revision 0.5.0, so the CI compile-proof job replaces (b) as the resolution. |
| `PCDN-PANEL-00-005` | Version for `rlvgl-platform` after 0.3.0 | (a) 0.3.1: bug fixes plus additive API, which Cargo treats as compatible within 0.3; (b) 0.4.0: signals the wire-behavior change but forces requirement bumps and receipts across dependents | **Resolved 2026-12-21 (owner: "Accept all").** (a). Nothing public is removed (INV-PANEL-6), and the old wire output never worked. The CRATES-CI amendment (`GATE-008`) makes the allocation. **Superseded 2026-12-22** by the owner's timing direction ("Ship as 0.2.x patch"; "v0.2.10 to be exact", §0): no post-0.3.0 version is allocated. The v0.2.10 allocation is CRATES-CI's (`GATE-008`); `rlvgl-platform` 0.2.8 is expected, pending that amendment. The reasoning behind (a) carries over: nothing public is removed, so a compatible minor-line bump suffices. |
| `PCDN-PANEL-00-006` | Target board for the example | (a) Espressif ESP-SparkBot; (b) Waveshare ESP32-S3-LCD-1.54; (c) identify the fork's "aibi" device with its author; (d) a board-neutral example, with pins as named constants marked unverified and no chipdb YAML yet | **Resolved 2026-12-21 (owner: "Accept all").** (d) for PANEL-02, then choose (b) before `GATE-011`: a buyable 240×240 ST7789 board. Neither candidate's pinout has been compared with GPIO 8–12. |
| `PCDN-PANEL-00-007` | Where to file the `examples/esp32-devkits-r` workspace defect (no `[workspace]` table, not in `members` or `exclude`; it cannot build as shipped) | (a) PANEL errata; (b) CRATES-CI errata, which owns the workspace/manifest boundary; (c) a conventional `fix:` with no family | **Resolved 2026-12-21 (owner: "Accept all").** (b). It is an SSD1306 example on ESP32 and outside PANEL's scope. The fix has the same shape as INV-PANEL-8. |
| `PCDN-PANEL-00-008` | How guard and transport errors are surfaced | (a) an additive inherent `try_flush(area, colors) -> Result<(), DisplayError>` that `DisplayDriver::flush` calls, discarding the result; (b) no new API, so failures are silent; (c) logging diagnostics | **Resolved 2026-12-21 (owner: "Accept all").** (a). It is additive and testable. (c) would need a new dependency, which INV-PANEL-7 forbids. |
| `PCDN-PANEL-00-009` | How PANEL relates to TEST-STRATEGY T-06 and BACKEND-ARCHITECTURE §G row 1 | (a) leave T-06 STM32H7-scoped, add a separate ESP32-S3 ST7789 smoke row, and tick §G row 1 only after `GATE-011`; (b) widen T-06 to any MCU; (c) leave both untouched | **Resolved 2026-12-21 (owner: "Accept all").** (a) |
| `PCDN-PANEL-00-010` | Rust shape of `init`'s parameters | (a) positional `init(delay_ms, invert: bool, madctl: u8)`; (b) a small `Copy` config struct with `Default` equal to the fork values | **Resolved 2026-12-21 (owner: "Accept all").** (b). It leaves room for offsets or rotation later without breaking the signature. |
| `PCDN-PANEL-00-011` | Who owns the fork author's device support | Owner direction, 2026-12-21: "I intend to offer 'maxi-tools' as the crate name, their device support goes there. Less of a semantic breakdown globally encoded in the crate name, but more organizational. It also offers them a branding oppertunity." Then: "under rlvgl ...", which names the crate `rlvgl-maxi-tools`. This came after the owner first proposed: "For maxi-tools, we might want to offer them the crate name and maintenance of that crate?" Shape: the fork author publishes and maintains, in their own repository, one crate named for their organization under the rlvgl prefix: `rlvgl-maxi-tools`. It holds all of their device support, the ESP32-S3 wiring and board support first, and depends on the published, fixed `rlvgl-platform` (`st7789`). The shared driver stays here under INV-PANEL-1 to 7. PANEL-02 shrinks to a board-neutral example or a pointer, and INV-PANEL-8 is amended. Rejected: a per-device name such as `rlvgl-platform-esp32s3`; the crate inside this workspace under CRATES-CI; the in-tree example only. | Direction given; the offer is the owner's to make. The name `rlvgl-maxi-tools` was unregistered on crates.io on 2026-12-21; crates.io treats `-` and `_` as the same. Still open on 2026-12-21: (1) whether rlvgl reserves the `rlvgl-` prefix for itself and for crates it endorses, and says so in its docs. (2) Whether the owner registers the name first and adds the author as a crates.io owner, or the author publishes it directly. (3) The crate's compatibility promise against `rlvgl-platform` versions, and whether rlvgl docs link to it. **Resolved 2026-12-22** by the owner's answers to the lead's three questions. "Who should register the crate name rlvgl-maxi-tools on crates.io?" → "maxi-tools publishes it (Recommended)": the fork author publishes the first version, and rlvgl does not reserve the name with a placeholder (open point 2). "What should rlvgl's docs say about crates named rlvgl-something that live outside the rlvgl repo?" → "Community crates page (Recommended)": a short docs page lists endorsed outside crates, `rlvgl-maxi-tools` first once it is published, and rlvgl makes no claim on the prefix (open point 1; `GATE-016`). "What should rlvgl-maxi-tools promise about the rlvgl-platform versions it works with, and do rlvgl's docs link to it?" → "Semver only, linked (Recommended)": the crate states which `rlvgl-platform` versions it needs, rlvgl promises nothing beyond semver, and rlvgl's docs link to the crate once it is published (open point 3). The name `rlvgl-maxi-tools` was still unregistered on crates.io on 2026-12-22. These answers do not shrink PANEL-02; the "PANEL-02 shrinks" clause in the shape above stays a possibility, not a decision, and INV-PANEL-8 is unchanged. **Annotated 2026-12-22 (§15 0.5.0).** Asked what form the maxi-tools ESP32-S3 support takes in v0.2.11, the owner answered "Example, as ratified (Recommended)": PANEL-02 is the detached example of INV-PANEL-8 and is not shrunk, and the offer of `rlvgl-maxi-tools` stands unchanged. |

## §13 Files Cited

- `platform/src/st7789.rs`, `platform/src/display.rs`, `platform/src/lib.rs`, `platform/Cargo.toml`, `core/src/widget.rs`;
- `examples/esp32-devkits-r/Cargo.toml`, root `Cargo.toml` (workspace `members`/`exclude`);
- `examples/esp32s3-st7789/Cargo.toml` and `examples/esp32s3-st7789/Cargo.lock` (added 0.7.0); esp-hal 1.3.0 `src/soc/mod.rs` and esp-hal 1.1.2 `src/soc/mod.rs` (the `__pre_init` `.rwtext` sections, upstream, added 0.7.0);
- `.github/workflows/ci.yml`, `scripts/crates_ci_workspace_contexts.json`, `scripts/crates_ci_package.py`, `scripts/pre-commit.sh`;
- `.github/workflows/gate-p-shards.yml:16-63,372-379`, `.cargo/config.toml`, `examples/esp32-devkits-r/.cargo/config.toml` (added 0.5.0);
- `docs/crates-ci/CRATES-CI-00-CONCEPTS.md` (§5, §15), `docs/crates-ci/ERRATA.md`;
- `docs/rendering/BACKEND-ARCHITECTURE.md:85-90`, `docs/TEST-STRATEGY.md:17`, `docs/releases/roadmap-pre-v0.2.md:34`;
- `docs/spec-index/PREFIX-REGISTRY.md`, `docs/spec-index/SBC-COMPATIBILITY.md`;
- `AGENTS.md:89`, `CLAUDE.md:286-292,625-674`, `NOTICES.md:102-118`;
- [ERRATA.md](ERRATA.md);
- the pinned parent SBC and Addenda;
- the intake evaluation `outputs/rlvgl-esp32s3-eval/REPORT.md` in the parent workspace (not in this repository).

## §14 Unblocks

This document is ratified and its PCDNs are resolved (2026-12-22). That unblocks the following, each still under the gates it names:

- **PANEL-01 — Driver fix and host test.** Implements INV-PANEL-1 through INV-PANEL-7 and INV-PANEL-10 in `platform/src/st7789.rs`. Adds the host wire test (`GATE-006`) and its CI unit (`GATE-007`), after the CRATES-CI amendment (`GATE-008`), on the `v0.2.10` patch branch and through its pull request into `main` (`GATE-012`); it ships in the v0.2.10 patch release. The 0.2.0 text said "after 0.3.0 (`GATE-012`)", which the owner's 2026-12-22 timing direction superseded. Resolves ERRATA-001 through ERRATA-005 on actual verification.
- **PANEL-02 — ESP32-S3 example.** Adds `examples/esp32s3-st7789/` under INV-PANEL-8: board-neutral first, then bound to the Waveshare ESP32-S3-LCD-1.54 before `GATE-011`. `GATE-010` waits on the owner's toolchain approval and `GATE-011` on a board in hand. PANEL-02 also owns the community crates page (`GATE-016`), whose `rlvgl-maxi-tools` entry waits on that crate's first publication. `PCDN-PANEL-00-011` is resolved without shrinking PANEL-02; a later decision could still shrink it to a pointer to `rlvgl-maxi-tools`, through an INV-PANEL-8 amendment first. *Added 0.5.0, ratified 2026-12-22, §15 0.6.0:* PANEL-02 ships in the v0.2.11 patch release through `GATE-017`, board-neutral, with the owner's toolchain approval given (§12, toolchain precondition). The sentence "`GATE-010` waits on the owner's toolchain approval and `GATE-011` on a board in hand" is superseded as to `GATE-010`; `GATE-011` still waits on a board in hand.
  - **v0.2.11 must meet:** `GATE-010` (Xtensa compile proof in CI), `GATE-018` (host test of the scene), `GATE-013` for the PANEL-02 change, and `GATE-017` (the route), together with the CRATES-CI amendments that admit the CI steps and allocate root `rlvgl` 0.2.11.
  - **Stay open after v0.2.11 and do not block it:** `GATE-009` (datasheet check), `GATE-011` (bench round), `GATE-014` (the `examples/esp32-devkits-r` filing), `GATE-015` (the TEST-STRATEGY smoke row) and `GATE-016` (the community crates page, whose `rlvgl-maxi-tools` entry waits on that crate's first publication).
  - **What the v0.2.11 release notes may claim:** that the example builds for ESP32-S3 in CI with the named toolchain, and that its scene reaches the bus as correctly framed bytes of the right count in a host test. They claim nothing about a panel: not that the example ran on a board, lit a panel or showed correct colors, no throughput figure, and no supported board, because the pins are the fork's and unverified (INV-PANEL-11). They do not list `rlvgl-maxi-tools` as available before it is published (`GATE-016`). They may credit the fork author for the example's pin and bus settings (INV-PANEL-10).
- **Filings outside PANEL.** `GATE-014` (the `examples/esp32-devkits-r` defect, in CRATES-CI's errata) and `GATE-015` (the TEST-STRATEGY smoke-row proposal) are separate changes in those owners' documents. PANEL does not make them.
- **Later phases, not admitted here:** the DMA flush path (BACKEND-ARCHITECTURE §G row 2) and further panel controllers. Each needs its own concepts doc or a §15 scope amendment.

No other BSP, release, CRATES-CI or hardware gate is unblocked.

## §15 Change Log

### 0.1.0 — 2026-12-21 — drafted

**Author:** RLVGL Maintainer (Claude), drafted at I. Abbott's direction
**Change kind:** semantic
**Touches:** INV-PANEL-1, INV-PANEL-2, INV-PANEL-3, INV-PANEL-4, INV-PANEL-5, INV-PANEL-6, INV-PANEL-7, INV-PANEL-8, INV-PANEL-9, INV-PANEL-10, INV-PANEL-11
**Summary:** Drafts the PANEL family root for SPI panel drivers. Admits the scope of the ST7789 driver fixes and an ESP32-S3 example from the maxi-tools/rlvgl fork, and freezes framing, packing, chunking, guards, init, API preservation, crate boundary, provenance and evidence rules. Records ten open owner decisions. Activates the family errata log with five diagnosed defects, and registers the prefix by owner direction ("New family PANEL (Recommended)", 2026-12-21). Unratified.

#### Rationale

The candidate's `st7789` driver is wrong on the wire (ERRATA-001, ERRATA-002), unusable on a cold panel (ERRATA-005), and unguarded (ERRATA-003, ERRATA-004). The fork's generic driver demonstrates the corrected framing. The owner treats display and device support as the highest-priority intake from forks, and chose a new PANEL family (not CRATES-CI or BACKEND-ARCHITECTURE) and landing after 0.3.0.

Alternatives considered and rejected:

- **Taking the fork crate as is.** It would add a second, ESP-named copy of a HAL-agnostic driver, a `log` dependency and an input stub, and leave the shared driver broken.
- **A CRATES-CI-only home.** CRATES-CI owns versions, receipts and lanes, not panel behavior, so the wire contract would have had no owning concepts doc.
- **Riding 0.3.0.** The owner chose to land after 0.3.0 so the release candidate and its receipts stay unchanged.

Five driver-shape choices are fixed here, not left to the PCDNs. Each departs from the fork where the fork was weaker:

- all guards run before window programming;
- `OutOfBoundsError` is the bounds error;
- inversion is an explicit parameter instead of an unconditional INVON;
- no `log` dependency;
- the existing `St7789Display` name and `new() -> Result` are kept.

Nothing is fixed or verified by this revision. The five errata stay diagnosed until resolving commits and real evidence are recorded.

### 0.1.1 — 2026-12-21 — provenance and PCDN-PANEL-00-011 recorded

**Author:** RLVGL Maintainer (Claude), recording I. Abbott's direction
**Change kind:** semantic
**Touches:** §9 provenance; INV-PANEL-8 (amendment note only); `PCDN-PANEL-00-011` (new)
**Summary:** Records changes that landed in commits `4a66575`, `7c0f52d` and `c9b2a11` without their own change-log entry or revision bump; this block records them after the fact and rewrites no earlier entry. `4a66575` lists all seven fork commits in §9 with their SHAs, from a read-only fetch of maxi-tools/rlvgl. It adds `PCDN-PANEL-00-011`, on offering the fork author an externally maintained crate for their device support, and notes that INV-PANEL-8 would be amended if the owner chooses it. `7c0f52d` records the owner's direction that the author's device support goes in one crate named for their organization, maintained in their own repository. `c9b2a11` records the owner's "under rlvgl ..." and names the crate `rlvgl-maxi-tools`. Name registration, the `rlvgl-` prefix policy and the compatibility promise stay open. Unratified.

#### Rationale

A per-device crate name such as `rlvgl-platform-esp32s3`, a crate inside this workspace under CRATES-CI, and the in-tree example alone were considered and rejected in `PCDN-PANEL-00-011`. The owner preferred an organization-named crate as an organizational boundary that also gives the author a branding opportunity. The revision number was not bumped by those commits, so this entry takes 0.1.1.

### 0.2.0 — 2026-12-21 — amended

**Author:** RLVGL Maintainer (Claude), recording I. Abbott's acceptance
**Change kind:** semantic
**Touches:** INV-PANEL-4, INV-PANEL-5, INV-PANEL-6, INV-PANEL-8, INV-PANEL-10, INV-PANEL-11; `GATE-005`, `GATE-007`, `GATE-008`, `GATE-010`, `GATE-014` (new), `GATE-015` (new); §4 board row, §10 TEST-STRATEGY and chipdb rows, NONGOAL-005, NONGOAL-009, §12 decision table, §14
**Summary:** The lead asked the owner "Take the other ten PANEL-00 decisions on my recommended answers?" and the owner answered "Accept all". This revision writes the leans of `PCDN-PANEL-00-001` to `-010` into the normative text and marks those rows resolved:

- INV-PANEL-4 requires an additive `try_flush(area, colors) -> Result<(), DisplayError>` that `DisplayDriver::flush` calls (`-008`).
- INV-PANEL-5 takes `init`'s parameters as a small `Copy` configuration struct whose `Default` equals the fork's values; exact Rust names are left to PANEL-01 (`-010`).
- INV-PANEL-6 lists `try_flush` and the configuration struct as the admitted additions.
- INV-PANEL-10 fixes attribution as an rlvgl-authored commit with a `Co-authored-by:` trailer for the fork author plus a header provenance line, with a NOTICES.md entry optional (`-001`), and the MIT election with an optional, non-blocking courtesy confirmation by the owner (`-002`).
- `GATE-007` is an explicit `cargo test -p rlvgl-platform --features st7789 --test <name>` intersection unit admitted via CRATES-CI §5 item 7 (`-003`).
- `GATE-010` is runbook-only verification, not a CI lane (`-004`).
- `GATE-008` allocates `rlvgl-platform` 0.3.1 (`-005`).
- INV-PANEL-8 makes the example board-neutral first, with pins as named constants marked unverified, then bound to the Waveshare ESP32-S3-LCD-1.54 before `GATE-011` (`-006`).
- `GATE-014` records that the `examples/esp32-devkits-r` defect is filed in CRATES-CI's errata, not PANEL's (`-007`).
- INV-PANEL-11 and `GATE-015` keep T-06 STM32H7-scoped, propose a separate ESP32-S3 ST7789 smoke row, and allow §G row 1 to be ticked only after `GATE-011` (`-009`).

Unratified.

#### Rationale

Considered and rejected, per decision:

- `-001`: committing with `--author` set to the fork author, which would credit them with rlvgl's adaptation; a header line alone, which leaves the history silent.
- `-002`: blocking PANEL-01 on the author's reply, which the dual license makes unnecessary.
- `-003`: relying on `host-test`, which does not enable `st7789` and would pass vacuously; a feature-enabled call hidden inside an existing unit.
- `-004`: a new esp-toolchain lane, which needs builder images that do not exist and a schema category `ci_lanes.json` lacks; deferring the example.
- `-005`: 0.4.0, which would force requirement bumps and receipts across dependents for a change that removes nothing.
- `-006`: committing now to the ESP-SparkBot or to identifying the fork's "aibi" device; a chipdb YAML before a board is in hand.
- `-007`: PANEL errata (out of scope) and an unfiled `fix:`.
- `-008`: no fallible API (silent failures); logging, which needs a dependency INV-PANEL-7 forbids.
- `-009`: widening T-06 to any MCU; leaving both documents untouched.
- `-010`: positional `init` arguments, which would break the signature when offsets or rotation arrive.

What did not change: this is not ratification. `GATE-004` stays open and the document stays a draft that authorizes no code, manifest, CI or release change. `GATE-005` stays open because `PCDN-PANEL-00-011` keeps three open sub-points: the `rlvgl-` prefix policy, who registers the crate name, and the compatibility promise. No frozen value changed: the 640-byte chunk bound, the init order and the default delays and parameters are as in 0.1.0. PANEL edits no CRATES-CI, TEST-STRATEGY or BACKEND-ARCHITECTURE document. The five errata stay diagnosed.

### 0.2.1 — 2026-12-22 — citations re-verified against main

**Author:** RLVGL Maintainer (Claude), at I. Abbott's direction
**Change kind:** editorial
**Touches:** §2 evidence pin; §3 TERM-011; §4 transport and CRATES-CI rows; INV-PANEL-6 and INV-PANEL-8 citations; §10 CRATES-CI row; `GATE-006`, `GATE-007`, `GATE-008` (`rust-version` clause), `GATE-010`; `PCDN-PANEL-00-003` and `-004` (annotations only); §13; ERRATA evidence pins
**Summary:** The draft was written against the unreleased candidate `4dd9029` and is now carried onto `main` at `7cd4875` (tag v0.2.9). Every `path:line` citation was re-checked there. `platform/src/st7789.rs`, `platform/src/display.rs`, `core/src/widget.rs`, `examples/esp32-devkits-r/Cargo.toml`, `NOTICES.md` and the cited planning docs are identical, so their citations stand, and evidence pins now name main with that identity noted. Shifted line numbers were corrected: `platform/Cargo.toml:19-21,76` → `:18-20,68`; `platform/src/lib.rs:158-159,263-264` → `:155-156,260-261`; `CLAUDE.md:289-295` → `:286-292`; `CLAUDE.md:628-676` → `:625-673`. Items that exist only on the candidate were reworded to what main has: `scripts/ci_lanes.json`, its `host-test` lane, `scripts/test_ci_lanes.py`, CRATES-CI §5 item 7, INV-C8 and INV-C9 (main's CRATES-CI-00 has §5 items 1–6 and INV-C1 to INV-C7; CI is the steps in `.github/workflows/ci.yml`); the `rust-version` floor rule at `AGENTS.md:393-401`, PCDN-48 and `scripts/msrv_floor_pending.json` (main's `platform/Cargo.toml` declares no `rust-version`). Unratified.

#### Rationale

A citation that names a file or rule absent from the branch the document lives on cannot be checked by a reviewer. The PCDN rows keep their original text, with a dated annotation, because rows are never rewritten. No decision, frozen value, gate obligation or errata status changed: `GATE-007` still requires an explicit feature-enabled test step outside the workspace test, and `GATE-008` still names a CRATES-CI amendment. Rejected: leaving the candidate citations in place with a note, which would leave unverifiable `path:line` cites in normative text.

### 0.3.0 — 2026-12-22 — amended

**Author:** RLVGL Maintainer (Claude), recording I. Abbott's direction and decisions
**Change kind:** semantic
**Touches:** §0 owner directions; header Status, Revision and Date; §1; §2 baseline; INV-PANEL-8 (`PCDN-PANEL-00-011` note only); NONGOAL-007; `GATE-005` (met), `GATE-008`, `GATE-012`, `GATE-016` (new); §12 owner-decision text and the `PCDN-PANEL-00-005` and `-011` rows; §14 PANEL-01 and PANEL-02; ERRATA intro, ERRATA-001 Fix and every entry's Tracking; the PANEL rows in `docs/spec-index/SBC-COMPATIBILITY.md`
**Summary:** Records two owner actions of 2026-12-22.

Timing. Asked "Should the ST7789 fix ship as a 0.2.x patch instead of waiting for 0.3.0?", the owner answered "Ship as 0.2.x patch", then named the release: "v0.2.10 to be exact". This supersedes the 2026-12-21 direction "After 0.3.0 (Recommended)". The baseline is now `main` at `7cd4875` (tag v0.2.9), whose driver is the one in the published `rlvgl-platform` 0.2.7, not the unreleased candidate. PANEL-01 follows the v0.2.9 procedure: a `v0.2.10` patch branch cut from `main`, then a pull request into `main` on which CI gates the change (`GATE-012`, obligation replaced, id kept). NONGOAL-007 now says PANEL does not edit the 0.3.0 candidate, which receives the fix when it rebases onto `main`. `GATE-008` no longer allocates a post-0.3.0 `rlvgl-platform` 0.3.1: it names a CRATES-CI amendment, under an owner-accepted PCDN there, that allocates the v0.2.10 versions. PANEL names the obligation; CRATES-CI allocates. `rlvgl-platform` 0.2.8 and root `rlvgl` 0.2.10 are the lead's working assumption, not an owner-accepted allocation. `PCDN-PANEL-00-005` stays in the table, marked superseded.

`PCDN-PANEL-00-011`. The owner answered the lead's three questions: "maxi-tools publishes it (Recommended)", so the fork author publishes the first version of `rlvgl-maxi-tools` and rlvgl reserves nothing; "Community crates page (Recommended)", so a short docs page lists endorsed outside crates, `rlvgl-maxi-tools` first once published, and rlvgl makes no claim on the prefix; and "Semver only, linked (Recommended)", so the crate states which `rlvgl-platform` versions it needs, rlvgl promises nothing beyond semver, and rlvgl's docs link to it once published. The name was still unregistered on crates.io on 2026-12-22. The page becomes `GATE-016`, owned by PANEL-02. With every PANEL PCDN resolved or superseded by owner decision, `GATE-005` is met. Unratified.

#### Rationale

The published `rlvgl-platform` 0.2.7 carries all five defects, and the 0.3.0 candidate is not yet released. The owner chose to fix the published line now rather than wait. Shipping on the 0.2 line as a patch fits because the fix removes nothing public (INV-PANEL-6). The reasoning that chose 0.3.1 over 0.4.0 in `-005` carries over to the 0.2 line. The owner named v0.2.10, and the branch-and-pull-request procedure is the route the last patch release, v0.2.9, took.

Alternatives considered and rejected:

- **Keeping "after 0.3.0".** Superseded by the owner. It would leave the known-broken driver as the only published one for as long as 0.3.0 takes.
- **Landing the fix on the 0.3.0 candidate as well.** NONGOAL-007 keeps the candidate untouched. It picks the fix up when it rebases onto `main`, so there is one fix commit, not two.
- **Fixing the version numbers in PANEL.** Versions belong to CRATES-CI (§10). PANEL records only the expected `rlvgl-platform` number, pending CRATES-CI's PCDN.
- **Renumbering `GATE-012` or dropping the `-005` row.** Ids never re-bind and rows are never removed, so the old text stays, marked superseded.
- **Shrinking PANEL-02 now.** The three `-011` answers concern the outside crate's name, listing and promise. They do not decide that PANEL-02 shrinks, so INV-PANEL-8 keeps its scope, and its earlier amend-first rule still applies to any later shrink.
- **Folding the community crates page into an existing gate.** It is a new deliverable with its own condition (list only once published), so it gets the next id, `GATE-016`.

What did not change: this is not ratification. `GATE-004` stays open and the document stays a draft that authorizes no code, manifest, CI or release change. No frozen value changed: the framing, packing, 640-byte chunk bound, guards, init order, default delays and parameters, and API surface are as in 0.2.0. INV-PANEL-1 to 7 and 9 to 11 are unchanged, and INV-PANEL-8's scope is unchanged. PANEL edits no CRATES-CI, TEST-STRATEGY or BACKEND-ARCHITECTURE document and writes no CRATES-CI amendment. The five errata stay diagnosed (🟡); nothing is fixed or verified.

### 0.4.0 — 2026-12-22 — ratified

**Author:** Ira Abbott (ratifier); recorded by RLVGL Maintainer (Claude)
**Change kind:** semantic
**Touches:** INV-PANEL-1, INV-PANEL-2, INV-PANEL-3, INV-PANEL-4, INV-PANEL-5, INV-PANEL-6, INV-PANEL-7, INV-PANEL-8, INV-PANEL-9, INV-PANEL-10, INV-PANEL-11, `PCDN-PANEL-00-001` to `-011`, `GATE-004`; header, §0, §8 traceability note, §14 lead-in; ERRATA status lines; the PANEL rows in `docs/spec-index/PREFIX-REGISTRY.md` and `docs/spec-index/SBC-COMPATIBILITY.md`; the `PANEL-NN[a-z]:` commit-subject prefix in `CLAUDE.md`
**Summary:** On 2026-12-22 the lead asked "Do you ratify PANEL-00 at revision 0.3.0?" and the owner, Ira Abbott, answered "Ratify". Ratification is the owner's act; this entry records it and does not perform it. `GATE-004` is met. Revision 0.3.0's content is ratified unchanged; this revision changes only the wording that ratification made false (draft status, the §0 authorization clause and the cross-document status rows) and registers the family's commit-subject prefix.

#### Rationale

With every PCDN resolved (`GATE-005`), the owner made the normative text authoritative so PANEL-01 can proceed on the v0.2.10 route. The revision number follows the convention of ratified families here, WLD-00 and CPY-00: ratification takes the next minor revision (0.2.0 in both) with an entry titled "ratified". Rejected: recording ratification in place at 0.3.0, which would make the ratified text and its record share a revision and hide which entry is the act.

What did not change: ratification authorizes PANEL-01 and PANEL-02 only under their gates. It allocates no version and changes no manifest, receipt, CI step or release record. PANEL-01 still waits on `GATE-008`, the CRATES-CI amendment for v0.2.10 under an owner-accepted PCDN there, and on `GATE-012`, the v0.2.10 patch-branch route; `GATE-006`, `GATE-007`, `GATE-009` to `GATE-011` and `GATE-013` to `GATE-016` stay open. No frozen value or invariant changed. The five errata stay diagnosed (🟡). Earlier change-log entries are unchanged.

### 0.4.1 — 2026-12-22 — PANEL-01 verification recorded

**Author:** RLVGL Maintainer (Claude)
**Change kind:** editorial
**Touches:** header Revision; §0 authorization clause (`GATE-008` status only); `GATE-006`, `GATE-007`, `GATE-008` (met); `GATE-012`, `GATE-013` (status notes); ERRATA intro, Index and ERRATA-001 to ERRATA-005 status, Fix, Verification and Tracking
**Summary:** Records the gates that PANEL-01 met on the v0.2.10 release-preparation branch and the errata it resolves. `GATE-006` is met by the host wire test in `052bdaa` (PANEL-01a) with nine recorded negative controls. `GATE-007` and `GATE-008` are met by CRATES-CI §15 amendment 0.1.42 (PCDN-49), recorded on that branch before the version, receipt and CI changes. ERRATA-001 to ERRATA-005 are resolved (🟢) by `052bdaa` on host wire evidence only.

#### Rationale

A gate is ticked only when its evidence exists. `GATE-012` stays open because the pull request from `v0.2.10` into `main` has not been opened or merged, so CI has not yet gated the change. `GATE-013` stays open because `scripts/pre-commit.sh` was not run: the WSL environment lacks `libudev-dev` and `arm-none-eabi-gcc`. `GATE-009` (datasheet check of the init sequence and delays), `GATE-010` (Xtensa example build), `GATE-011` (bench round) and `GATE-014` to `GATE-016` are untouched and stay open. Rejected: ticking `GATE-012` on the local branch, which would claim a CI result that does not exist.

What did not change: no normative text, frozen value, invariant or PCDN row changed; the gate obligations are as ratified in 0.4.0, with status notes added. Nothing is claimed on hardware (INV-PANEL-11): no panel is recorded as lit and no throughput figure is given. BACKEND-ARCHITECTURE §G row 1 stays unchecked. Earlier change-log entries are unchanged.

### 0.5.0 — 2026-12-22 — drafted (unratified): PANEL-02 in v0.2.11

**Author:** RLVGL Maintainer (Claude), drafting I. Abbott's direction and decisions
**Change kind:** semantic (normative changes, unratified) plus editorial (status records)
**Touches:** header Status and Revision; §0 (`GATE-012` status, new owner-direction paragraph); §1 item 2; INV-PANEL-8 (scene/wiring split bullet, board-neutral record, root-manifest clarification, `PCDN-PANEL-00-011` note); INV-PANEL-10 (example commit); INV-PANEL-11 (release notes); §10 esp-hal row and a new toolchain row; `GATE-010` (obligation replaced, id kept), `GATE-012` (met), `GATE-013` (status), `GATE-017` (new), `GATE-018` (new); §12 toolchain precondition (new), owner-decision text and the `PCDN-PANEL-00-004` and `-011` rows (annotations only); §13; §14 PANEL-02
**Summary:** Drafts PANEL-02 into the v0.2.11 patch release on the owner's decisions of 2026-12-22, and records the v0.2.10 outcome. This entry is unratified until the owner ratifies it. Until then the ratified text that it marks as superseded stays normative, and the drafted text authorizes no code, manifest, CI or release change.

Owner words recorded, all of 2026-12-22:

- Change of plan: "let's carve out the maxi-tools S3 support into v0.2.11 similarly.  We then base out v0.3.0 on the last v0.2.x one we exhaust the useful external incorporations, retaining contribution via merge commit."
- Form of the S3 support: "Example, as ratified (Recommended)".
- Toolchain: "Install in WSL (Recommended)".
- Board: "No board yet".
- Version: "Bump root rlvgl only (Recommended)".
- CI: "we will also need the extensa chain in the pipeline for this, right?  Along with some tests?" and "or at least compile proof ...", then, on ordering against a wider CI image refresh, "S3 first, refresh second (Recommended)".

Normative changes (drafted, unratified):

- §1: item 2 ships in v0.2.11 instead of being tied to no release.
- INV-PANEL-8: the example is split into a scene module that depends only on rlvgl crates and builds for the host, and the esp-hal wiring. "MUST NOT change the root manifest" is clarified to mean the workspace `members` and `exclude` lists; the root version bump is CRATES-CI's allocation. The board-neutral v0.2.11 shipment is recorded; the Waveshare binding before `GATE-011` is unchanged.
- INV-PANEL-10: the commit adding the example counts as landing adapted code (the fork's pin and bus values), carries the `Co-authored-by:` trailer, and reaches `main` through a merge commit.
- INV-PANEL-11: the evidence limit extends to release notes.
- `GATE-010`: the runbook-only `--manifest-path` build is replaced by a CI compile-proof job on a GitHub-hosted runner, toolchain from `esp-rs/xtensa-toolchain` pinned to a release tag, Xtensa Rust pinned to `1.100.0.0`, release mode, run in the example directory. It needs a CRATES-CI admission. `examples/esp32-devkits-r` is out of the job for v0.2.11 (`GATE-014`). The old text stays visible as superseded.
- `GATE-017` (new): the v0.2.11 patch-branch route, landing by merge commit.
- `GATE-018` (new): a host test of the scene through `St7789Display` over a mock bus, with window framing and full-panel byte count asserted, run in CI's host job with a recorded negative control; host byte evidence only.
- §10: a compose row for the Xtensa toolchain and its action.
- §14: PANEL-02's v0.2.11 gates, the gates that stay open, and what the release notes may claim.
- `PCDN-PANEL-00-004` and `-011`: annotated with the owner's 2026-12-22 words. Rows are not rewritten.

Status records (editorial; they record facts and need no ratification):

- `GATE-012` met: SoftOboros/rlvgl#233 passed CI run 51090881379, creator-e2e run 51090881369 and Gate P runs 51090881459 (pull_request) and 51090530386 (push), all `success`, on head `b448359`, and was merged as merge commit `5cb05cc1086ea01cb190caa99df52b5695345fd7` at 2026-12-22T21:09:03Z. The GitHub release's tag as published is `v.0.2.10`, at `5cb05cc`. Publication to crates.io is not recorded.
- `GATE-013`: met for PANEL-01 on Gate P's `precommit` job, which runs `scripts/pre-commit.sh` (`.github/workflows/gate-p-shards.yml:59-63`) and must succeed for Gate P to succeed (`:372-379`). It stays open for PANEL-02.
- The `esp` toolchain install in WSL, with its versions and logs, is recorded as a precondition. It meets no gate.

#### Rationale

The owner chose to take the remaining maxi-tools S3 support as its own patch release, like v0.2.10, and to keep the contributor's credit on `main` through merge commits. After v0.2.10 the fork has no driver code left to take; what remains is the demo, which PANEL-02 rewrites, and the input stub, which INV-PANEL-9 excludes. `PCDN-PANEL-00-004` was resolved runbook-only with a stated revisit condition, a second Xtensa example; this example is that second one, and the owner asked for compile proof in the pipeline. A plain hosted runner with the esp-rs action needs no new builder image, so the compile proof does not wait for the image refresh. Pinning the Xtensa Rust version to the local install keeps local and CI results comparable. The working-directory requirement follows from how Cargo finds configuration, which a `--manifest-path` build from the root would bypass. A compile proof alone shows nothing about what the example draws, so `GATE-018` adds a host test of the scene's bytes, which needs the scene separated from esp-hal. With no board in hand, nothing about glass can be claimed, so the release notes are held to the same evidence limit as PANEL's own documents.

Alternatives considered and rejected:

- **An in-tree board or device-support crate** for the S3 support in v0.2.11. Rejected by the owner's "Example, as ratified (Recommended)": device support goes to `rlvgl-maxi-tools` outside this repository (`PCDN-PANEL-00-011`), and a crate in this workspace would need a members change and a CRATES-CI publication.
- **Refresh first:** move the CI builder image to a newer base with the Xtensa toolchain, then add the compile proof inside it. Rejected by "S3 first, refresh second (Recommended)"; the refresh is a later, separate change outside PANEL's scope, which may move the job into the image.
- **All in one release:** fold PANEL-02 into v0.3.0, or into one release together with the CI refresh. Rejected by the change of plan, which carves the S3 support out into v0.2.11 and bases v0.3.0 on the last v0.2.x release, and by "S3 first, refresh second".
- **Keeping runbook-only verification.** Its revisit condition is met, and the owner asked for the chain in the pipeline.
- **Building from the repository root with `--manifest-path`,** as the superseded text said. Cargo would not read the example's `.cargo/config.toml`, so the build would miss its Xtensa target and `build-std` settings.
- **Including `examples/esp32-devkits-r` in the job.** It cannot build as shipped (`GATE-014`); including it would make the job fail on a defect PANEL does not own. It is excluded, and the exclusion is stated.
- **Binding the example to the Waveshare board now.** The owner has no board yet; INV-PANEL-8 keeps the binding as a precondition of `GATE-011`.
- **Bumping other crates.** The owner chose to bump the root `rlvgl` crate only; no crate packages the example.

What did not change: INV-PANEL-1 to INV-PANEL-7 and INV-PANEL-9, every frozen value (framing, packing, the 640-byte chunk bound, guards, init order, default delays and parameters, API surface), `GATE-009`, `GATE-011`, `GATE-014`, `GATE-015` and `GATE-016`, and every earlier change-log entry. No new PCDN is opened. PANEL writes no CRATES-CI amendment: the v0.2.11 version allocation and the CI admissions are owed by CRATES-CI (expected PCDN-50, §15 amendment 0.1.43). Nothing is claimed on hardware (INV-PANEL-11), and no example has been built yet. The five errata are unchanged.

### 0.6.0 — 2026-12-22 — ratified: revision 0.5.0

**Author:** Ira Abbott (ratifier); recorded by RLVGL Maintainer (Claude)
**Change kind:** semantic
**Touches:** §1 item 2; INV-PANEL-8, INV-PANEL-10, INV-PANEL-11 (the 0.5.0 additions); §10 esp-hal and toolchain rows; `GATE-010`, `GATE-017`, `GATE-018`; `PCDN-PANEL-00-004` and `-011` (annotations); §14 PANEL-02; header Status and Revision; §0 (authorization clause and a new owner-act paragraph); the "drafted, unratified" markers on the 0.5.0 text; the PANEL rows in `docs/spec-index/SBC-COMPATIBILITY.md`
**Summary:** On 2026-12-22 the lead asked "Do you ratify PANEL-00 revision 0.5.0 for v0.2.11: ratify, or not yet?" and the owner, Ira Abbott, answered "Ratify". Ratification is the owner's act; this entry records it and does not perform it. The ratified content is revision 0.5.0 as it stands at commit `9867f12`, unchanged. Its drafted text is now normative, and the ratified text it marked as superseded (the runbook-only `GATE-010`, `PCDN-PANEL-00-004` resolution (b), and §1's "not tied to a release") is no longer normative. This revision changes only the wording that ratification made false: each "drafted, unratified" marker on the 0.5.0 text now reads "ratified 2026-12-22, §15 0.6.0"; the `GATE-010` lead-in and the `PCDN-PANEL-00-004` row say which text governs; the header, §0 and the cross-document status rows record the act. Superseded text stays visible with its dates.

#### Rationale

The owner made the v0.2.11 plan authoritative so PANEL-02 can proceed on its route. The revision number follows this document's own convention from 0.4.0: ratification takes the next minor revision, with an entry titled "ratified", so the ratified content (0.5.0) and the record of the act (0.6.0) do not share a revision. The drafted markers are rewritten rather than left in place because a reader must be able to tell from the clause itself which text is normative; the 0.5.0 annotations in the `PCDN-PANEL-00-004` and `-011` rows and in §0 are kept as written, with a dated ratification note appended, because rows and recorded owner words are never rewritten. Rejected: recording the ratification inside the 0.5.0 entry, which would hide the act; deleting the superseded `GATE-010` text, which would lose the record of what was ratified at 0.3.0.

What did not change: no normative meaning. Ratification authorizes PANEL-02 only under its gates. It allocates no version and changes no manifest, receipt, CI step or release record: root `rlvgl` 0.2.11 and the CI admissions of `GATE-010` and `GATE-018` are still owed by CRATES-CI (expected PCDN-50, §15 amendment 0.1.43). `GATE-010`, `GATE-013` (PANEL-02 half), `GATE-017` and `GATE-018` stay open until their evidence exists; `GATE-009`, `GATE-011` and `GATE-014` to `GATE-016` stay open. No frozen value or invariant other than the 0.5.0 additions changed, and those are as drafted. Nothing is claimed on hardware (INV-PANEL-11), and no example had been built when this was recorded. The five errata are unchanged. Earlier change-log entries are unchanged.

### 0.7.0 — 2026-12-22 — amended and ratified by the owner's answers: esp-hal 1.3 pins and a committed lockfile

**Author:** Ira Abbott (ratifier, by answering the lead's questions); recorded by RLVGL Maintainer (Claude)
**Change kind:** semantic
**Touches:** header Status and Revision; §0 (new owner-decision paragraph); INV-PANEL-8 (dependency-pin bullet amended, lockfile bullet added); §9 disposition of `examples/aibi_face_demo.rs`; §10 esp-hal row; `GATE-010` and `GATE-018` (`--locked` sentence added); §13; the PANEL row in `docs/spec-index/SBC-COMPATIBILITY.md`
**Summary:** Two ratified clauses could not both hold for the ESP32-S3 example. INV-PANEL-8 pinned the example to the dependency versions of `examples/esp32-devkits-r/Cargo.toml:36-40` (esp-hal "1.0", esp-bootloader-esp-idf "0.4", esp-backtrace "0.18", esp-println "0.16", esp-alloc "0.7"), which resolve to esp-hal 1.0.0 to 1.2.0 at most; `GATE-010` pins Xtensa Rust `1.100.0.0`. With those esp-hal versions the firmware compiles and then fails to link on that compiler. On 2026-12-22 the lead asked the owner which clause should change, stating "Your choice is recorded as ratifying that amendment." The owner, Ira Abbott, answered "Move to esp-hal 1.3 (Recommended)". The lead then asked whether the example should commit its own `Cargo.lock`, and the owner answered "Commit a lockfile (Recommended)". This revision writes both answers into INV-PANEL-8 and is ratified by them. The superseded pin bullet, §9 wording and §10 policy stay visible with their dates.

Owner answers recorded verbatim, both of 2026-12-22:

- Pin conflict. Chosen option, "Move to esp-hal 1.3 (Recommended)", whose text was: "Amend INV-PANEL-8: the example pins esp-hal 1.3, esp-bootloader-esp-idf 0.7, esp-backtrace 0.21, esp-println 0.19, esp-alloc 0.12 and rust-version 1.100. This is the current esp-hal line and is what built and linked locally. The example no longer matches esp32-devkits-r, which already cannot build as shipped." Rejected option: "Older Xtensa compiler", which would have kept the devkits pins and amended `GATE-010`'s Xtensa Rust version instead.
- Lockfile. Chosen option, "Commit a lockfile (Recommended)", whose text was: "The example carries the Cargo.lock that built locally, and CI builds with --locked, so CI proves exactly what was built here. The release tooling does not track this file, so it needs no receipt entry." Rejected option: "No lockfile".

Evidence for the conflict (local builds with Xtensa Rust `1.100.0.0`, `rustc 1.100.0-nightly (860c29730 2026-11-16)`, in WSL; logs under `outputs/rlvgl-v0211-prep/panel02/logs/` in the parent workspace):

- With esp-hal 1.0.0 (`xt-build4-esphal100.log`), 1.1.2 (`xt-build2.log`) and 1.2.0 (`xt-build6-esphal120.log`) the firmware compiles and the link fails in `__pre_init` in `.rwtext`: "dangerous relocation: l32r: literal placed after use". The devkits pin on esp-bootloader-esp-idf 0.4 holds `esp-rom-sys` at 0.1.4, which esp-hal 1.3.0 cannot compile against, so the devkits pins cannot reach esp-hal 1.3.
- Cause, as read from the sources and the emitted assembly: esp-hal up to 1.2 emits the `.rwtext` section switch and the `.literal` lines for `__pre_init` as two separate `global_asm!` blocks, and this compiler emits them in the opposite order, so the literals land in flash after their use in IRAM. esp-hal 1.3.0 puts the section in one `.pushsection .rwtext` … `.popsection` block.
- The esp-hal 1.3 family (esp-hal 1.3.0, esp-bootloader-esp-idf 0.7.0, esp-backtrace 0.21.0, esp-println 0.19.0, esp-alloc 0.12.0, xtensa-lx-rt 0.24.0) links: `xt-build8-esphal13x.log`, `xt-build-final.log`.

Normative changes (ratified by the owner's answers):

- INV-PANEL-8: the example is pinned to esp-hal 1.3, esp-bootloader-esp-idf 0.7, esp-backtrace 0.21, esp-println 0.19 and esp-alloc 0.12, with `rust-version` 1.100, and no longer matches `examples/esp32-devkits-r`.
- INV-PANEL-8: the example commits the `Cargo.lock` that built locally; the CI compile-proof job (`GATE-010`) and the host test step (`GATE-018`) build with `--locked`. The release tooling does not track this file, so it needs no receipt entry.
- `GATE-010` and `GATE-018`: one sentence each requiring `--locked`. The rest of both gates is unchanged; in particular `GATE-010` keeps Xtensa Rust `1.100.0.0` and the `v1.7.0` action tag.
- §9 and §10: the disposition of `aibi_face_demo` and the esp-hal row name the 1.3 family; the §10 divergence policy now says a pin move is a PANEL amendment and moves the lockfile with it.

#### Rationale

The owner chose to move the example forward rather than the compiler back. esp-hal 1.3 is the current line, it is what built and linked locally, and an older Xtensa Rust would need another toolchain install and a new CI pin while the devkits example it would match cannot build as shipped anyway (`GATE-014`). The lockfile makes the CI compile proof a proof of the local build: without it, the CI job would resolve dependency versions fresh on every run, so a new esp-hal patch release could change or break the build with no change in this repository. The release tooling reads only the workspace contexts it lists, so the detached example's lockfile needs no receipt admission.

The revision takes one number for both the amendment and its ratification, unlike 0.5.0 and 0.6.0, because here they are one act: the question stated that the owner's choice would be recorded as ratifying the amendment, and the chosen option's text is the amendment. A separate drafted revision would record a state, amended but unratified, that never existed. Rejected: a drafted 0.7.0 followed by a ratifying 0.8.0, for that reason; marking the clause unratified, which would contradict the owner's answer; deleting the superseded pin bullet, which would lose the record of what was ratified at 0.3.0.

What did not change: INV-PANEL-1 to INV-PANEL-7, INV-PANEL-9 to INV-PANEL-11, every frozen value, the other INV-PANEL-8 bullets (detached crate, path dependency on `rlvgl-platform` with `st7789`, esp-hal wiring inside the example, rlvgl widgets, scene/wiring split, board-neutral pins), the Waveshare binding before `GATE-011`, and every earlier change-log entry. No gate is ticked. This revision allocates no version and changes no CI step or receipt: root `rlvgl` 0.2.11 and the CI admissions of `GATE-010` and `GATE-018` are still owed by CRATES-CI (expected PCDN-50, §15 amendment 0.1.43). Nothing is claimed on hardware (INV-PANEL-11). The five errata are unchanged.

### 0.7.1 — 2026-12-22 — PANEL-02 local evidence recorded

**Author:** RLVGL Maintainer (Claude)
**Change kind:** editorial
**Touches:** header Revision; `GATE-010`, `GATE-013`, `GATE-018` (status notes only)
**Summary:** Records the local evidence for PANEL-02 on the v0.2.11 release-preparation branch and the gates that still wait for the pull request. `c688989` (PANEL-02a) adds the example under INV-PANEL-8 as amended in 0.7.0, with its committed `Cargo.lock` and the `Co-authored-by:` trailer for Maxi Boch (INV-PANEL-10). CRATES-CI §15 amendment 0.1.43 (PCDN-50) allocates root `rlvgl` 0.2.11 and admits the CI job and step, which `a4a5fef` adds.

Local evidence, all on 2026-12-22 in WSL: the Xtensa release build with `--locked` from the example directory, from a clean target directory, links the firmware; the host scene test runs 4 tests and passes with `--locked`; five negative controls turn it red and the restored source is green; `cargo fmt --check` and clippy with `-D warnings` for the host (all targets) and for `xtensa-esp32s3-none-elf` pass.

#### Rationale

A gate is ticked only when its evidence exists. `GATE-010` and `GATE-018` each require a CI result on the v0.2.11 pull request, which has not been opened. The `GATE-013` PANEL-02 half requires Gate P's `precommit` job on that pull request; `scripts/pre-commit.sh` cannot run in the local WSL environment, which lacks `libudev-dev` and `arm-none-eabi-gcc`. `GATE-017` is met only when that pull request merges as a merge commit with CI green. Rejected: ticking `GATE-010` or `GATE-018` on the local runs, which would claim CI results that do not exist.

What did not change: no normative text, frozen value, invariant or PCDN row. No gate is ticked. `GATE-009`, `GATE-011` and `GATE-014` to `GATE-016` stay open. Nothing is claimed on hardware (INV-PANEL-11): the example has not been run on a board, and no panel is recorded as lit. The five errata are unchanged. Earlier change-log entries are unchanged.

### 0.7.2 — 2026-12-23 — PANEL-02 gates met; CI form on the 0.3.0 line recorded

**Author:** RLVGL Maintainer (Claude)
**Change kind:** editorial
**Touches:** header Revision and Date; `GATE-010`, `GATE-013`, `GATE-017`, `GATE-018` (met); `GATE-007`, `GATE-010`, `GATE-018` (status notes for the 0.3.0 line); the PANEL rows in `docs/spec-index/SBC-COMPATIBILITY.md`
**Summary:** Records the gates PANEL-02 met when SoftOboros/rlvgl#234 merged into `main` as merge commit `87d6a1f` at 2026-12-23T12:29:18Z, and how the PANEL tests run on the 0.3.0 line.

Evidence for the gates, read from GitHub on 2026-12-24 UTC: four runs on head `1374115`, all `success`. They are CI 51197989665 (jobs `esp32s3-st7789` and `build`, with the example's scene-test step), creator-e2e 51197989834, and Gate P 51197989748 (pull_request) and 51197837731 (push), each with `gate-p / precommit` `success`. The runs were made on 2026-12-22; the merge followed on 2026-12-23.

The 0.3.0 line (CRATES-CI §15 0.1.46, ratified in 0.1.47; commit `dd4d1c2`): the commands of `GATE-007` and `GATE-018` are lane units `platform-st7789-wire` and `esp32s3-st7789-scene` of `ci.yml` job `build`. They run on both the stable and the nightly lane, and the two direct steps are gone. The `GATE-010` job is unchanged and is recorded as a vendor-toolchain job, which belongs to no lane.

#### Rationale

A gate is ticked only when its evidence exists, and each of these four named a result on the v0.2.11 pull request or its merge. On the 0.3.0 line, a workflow's Cargo commands belong to lane units, so the two steps changed form there; the commands did not change. Rejected: rewording `GATE-007` and `GATE-018`, whose text describes the v0.2.x form they were met in.

What did not change: no normative text, frozen value, invariant or PCDN row. `GATE-009`, `GATE-011` and `GATE-014` to `GATE-016` stay open. Nothing is claimed on hardware (INV-PANEL-11): the example has not been run on a board, and no panel is recorded as lit. The five errata are unchanged. Earlier change-log entries are unchanged.
