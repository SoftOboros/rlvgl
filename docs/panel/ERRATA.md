<!-- ERRATA.md — Living PANEL (SPI panel drivers) issue log, activated from the pinned SBC ERRATA template. -->
# ERRATA — PANEL

**Family:** PANEL
**Phase docs:** `docs/panel/PANEL-*.md`
**Governed by:** [SBC-00](https://github.com/iraabbott/softoboros.com/blob/ddafeb3ffb20ab4ff924b925d88ca47577f2bafb/docs/spec-before-code/docs/SBC-00-CONCEPTS.md) SBC-INV-7 and SBC-INV-10; [Addendum B](https://github.com/iraabbott/softoboros.com/blob/ddafeb3ffb20ab4ff924b925d88ca47577f2bafb/docs/spec-before-code/docs/SBC-00-ADDENDUM-B.md). Activated 2026-12-21 from the pinned parent ERRATA template (`docs/spec-before-code/templates/ERRATA.md` at `ddafeb3`), together with the family's prefix registration and its draft concepts document [PANEL-00](PANEL-00-CONCEPTS.md). The log is activated before any PANEL behavior change. No absence of earlier issues is inferred.

## Status legend

| Icon | Meaning |
| --- | --- |
| 🟢 | resolved — fix landed and verification recorded |
| 🟡 | diagnosed — root cause known and fix prescription clear |
| 🔴 | open — undiagnosed or unresolved |
| ⚪ | deviation-pending-ratification — awaiting §15 amendment |

## Open Questions

*One line per ⚪ or 🔴 entry; remove when entry reaches 🟢 or 🟡.*

| EOQ id | Errata | Ask |
| --- | --- | --- |
| *(none)* | — | — |

All five entries below are diagnosed. All five defects are present on `main` at `7cd4875` (tag v0.2.9) and in the published `rlvgl-platform` 0.2.7, whose driver is that file. Their fix prescriptions sit in PANEL-00, ratified 2026-12-22; the fix is to ship in the v0.2.10 patch release (PANEL-00 §0, owner direction 2026-12-22). The owner decisions that gate the fix (`PCDN-PANEL-00-001` through `PCDN-PANEL-00-011`) are tracked in PANEL-00 §12, not here. Ratifying PANEL-00 does not change any entry's status. An entry turns 🟢 only once a resolving commit and real verification are recorded.

## Index

| Id | Title | Status | Phase | First seen |
| --- | --- | --- | --- | --- |
| `ERRATA-001` | ST7789 window address bytes are sent as commands (D/C low) | 🟡 | PANEL-00 §5 (executes in PANEL-01) | 2026-12-21 |
| `ERRATA-002` | RGB565 green channel packed with the wrong mask | 🟡 | PANEL-00 §5 (executes in PANEL-01) | 2026-12-21 |
| `ERRATA-003` | Flush sends one SPI transaction per pixel and discards transport errors | 🟡 | PANEL-00 §6 (executes in PANEL-01) | 2026-12-21 |
| `ERRATA-004` | Flush has no window-bounds or pixel-count guard | 🟡 | PANEL-00 §6 (executes in PANEL-01) | 2026-12-21 |
| `ERRATA-005` | Driver offers no way to initialize the panel | 🟡 | PANEL-00 §7 (executes in PANEL-01) | 2026-12-21 |

## ERRATA-001 — ST7789 window address bytes are sent as commands (D/C low)

**Status:** 🟡 diagnosed — fix prescribed by PANEL-00 INV-PANEL-1 (ratified 2026-12-22); no resolving commit
**First seen:** 2026-12-21
**Owning phase:** PANEL-00, [concepts](PANEL-00-CONCEPTS.md) §5; executes in PANEL-01

### Symptom

Pinned to `main` at `7cd4875`; the file is byte-identical at `4dd9029`, where the entry was first diagnosed. `St7789Display::set_window` (`platform/src/st7789.rs:35-52`) passes each window command and its four address bytes to one `send_commands` call: CASET at `:37-43` and RASET at `:44-50`. A host wire capture of the `release/v0.1.9` candidate (evaluation `outputs/rlvgl-esp32s3-eval/REPORT.md`, "Host verification", in the parent workspace) records the stream as `[(Cmd,2A),(Cmd,00),(Cmd,0A)…]`. The column and row parameters go out with D/C low.

### Root cause

`display-interface`'s `WriteOnlyDataCommand::send_commands` drives D/C low for every byte in its slice. The ST7789 reads each such byte as a new instruction, not as a parameter of 0x2A/0x2B. So the address window is never programmed. RAMWR (`:51`) then writes into whatever window the controller already had. Any address byte that equals a command code also runs that command. For example, a column start of 1 sends 0x01 (SWRESET), 16 sends 0x10 (SLPIN) and 40 sends 0x28 (DISPOFF).

### Fix

Prescribed by PANEL-00 §5 INV-PANEL-1. Send each command byte alone through `send_commands`, then send its parameter bytes through `send_data` (D/C high). The fork's `set_window` already has this shape (PANEL-00 §9). It lands in PANEL-01, in the v0.2.10 patch release (PANEL-00 §0 and `GATE-012`, revision 0.3.0; the earlier text said after the 0.3.0 release, which the owner's 2026-12-22 timing direction superseded). No resolving commit exists.

### Verification

PANEL-00 `GATE-006`: a host wire test asserts the exact D/C-tagged byte stream for a reference window. It needs a recorded negative control: neutralize the fix, see the test go red, restore it, see it go green. The evaluation's harness already fails on `4dd9029`, whose driver file is byte-identical to main's at `7cd4875`. That shows the test can fail. It is not yet evidence for the fix. Hardware behavior stays unclaimed until `GATE-011`.

### Tracking

PANEL-00 §15 0.1.0 (draft); timing and baseline per §15 0.3.0. Related: ERRATA-002, ERRATA-004. BACKEND-ARCHITECTURE §G row 1 (`docs/rendering/BACKEND-ARCHITECTURE.md:89`) stays unchecked.

## ERRATA-002 — RGB565 green channel packed with the wrong mask

**Status:** 🟡 diagnosed — fix prescribed by PANEL-00 INV-PANEL-2 (ratified 2026-12-22); no resolving commit
**First seen:** 2026-12-21
**Owning phase:** PANEL-00, [concepts](PANEL-00-CONCEPTS.md) §5; executes in PANEL-01

### Symptom

Pinned to `main` at `7cd4875`; the file is byte-identical at `4dd9029`, where the entry was first diagnosed. In `platform/src/st7789.rs:69` the low byte of each pixel is built as `((color.1 as u16 & 0b111_000) << 3 | (color.2 as u16 >> 3)) as u8`. Pure green `Color(0, 255, 0, _)` should go out as RGB565 `0x07E0`. It goes out as `0x07C0` (evaluation wire capture: `(Data,07),(Data,C0)`).

### Root cause

The low three bits of the 6-bit green field are bits 4..2 of the 8-bit channel, so the mask should be `0b0001_1100`. The code uses `0b0011_1000` (bits 5..3). Bit 5 shifts past bit 7 and the `as u8` cast drops it silently. Green resolution falls from 6 bits to 5, and the 8-bit values shift. The high byte (`:68`) is correct.

### Fix

Prescribed by PANEL-00 §5 INV-PANEL-2: compute `(r >> 3) << 11 | (g >> 2) << 5 | (b >> 3)` and send it most significant byte first. No resolving commit exists.

### Verification

PANEL-00 `GATE-006`. The reference vectors in INV-PANEL-2 cover full green (`07 E0`) and a mid green that sets only bits 4..2 (`(0, 28, 0)` → `00 E0`). The negative control is the same as in ERRATA-001.

### Tracking

PANEL-00 §15 0.1.0 (draft); timing and baseline per §15 0.3.0. Related: ERRATA-001.

## ERRATA-003 — Flush sends one SPI transaction per pixel and discards transport errors

**Status:** 🟡 diagnosed — fix prescribed by PANEL-00 INV-PANEL-3 (ratified 2026-12-22); no resolving commit
**First seen:** 2026-12-21
**Owning phase:** PANEL-00, [concepts](PANEL-00-CONCEPTS.md) §6; executes in PANEL-01

### Symptom

Pinned to `main` at `7cd4875`; the file is byte-identical at `4dd9029`, where the entry was first diagnosed. `DisplayDriver::flush` (`platform/src/st7789.rs:64-73`) calls `send_data` once per pixel on a 2-byte buffer (`:66-71`). Each call is a separate `SpiDevice` transaction. A full 240×240 frame therefore takes 57,600 transactions, where 640-byte chunks would take 180 (evaluation "Overlap" table). The result of each call is dropped with `let _ =` (`:70`), so after a bus or D/C error the loop still sends every remaining pixel.

### Root cause

The driver has no staging buffer, and its loop ignores errors. Each transaction re-frames chip select and re-drives D/C. Nothing reaches the caller, because `DisplayDriver::flush` returns `()` and the driver has no fallible entry point either.

### Fix

Prescribed by PANEL-00 §6 INV-PANEL-3: a fixed stack buffer of at most 640 bytes, one `send_data` per full chunk plus one for the tail, and a stop at the first interface error. The error is reported through the additive `try_flush` (INV-PANEL-4; `PCDN-PANEL-00-008`, resolved 2026-12-21). No resolving commit exists.

### Verification

PANEL-00 `GATE-006` asserts the number of data transactions for a reference window that is larger than one chunk. It also asserts that nothing is sent after an injected interface error. This entry treats the per-pixel framing as a defect, not as a performance preference. The driver shipped as the BACKEND-ARCHITECTURE §G row 1 portability example, and at one transaction per pixel it cannot serve a full frame at any useful rate. Throughput on hardware is not claimed until `GATE-011`.

### Tracking

PANEL-00 §15 0.1.0 (draft); timing and baseline per §15 0.3.0. The DMA flush path (BACKEND-ARCHITECTURE §G row 2) is a separate future phase (PANEL-00 §11 NONGOAL-001), not this fix.

## ERRATA-004 — Flush has no window-bounds or pixel-count guard

**Status:** 🟡 diagnosed — fix prescribed by PANEL-00 INV-PANEL-4 (ratified 2026-12-22); no resolving commit
**First seen:** 2026-12-21
**Owning phase:** PANEL-00, [concepts](PANEL-00-CONCEPTS.md) §6; executes in PANEL-01

### Symptom

Pinned to `main` at `7cd4875`; the file is byte-identical at `4dd9029`, where the entry was first diagnosed. `set_window` (`platform/src/st7789.rs:35-52`) computes `area.x + area.width - 1` and `area.y + area.height - 1` on `i32` fields (`core/src/widget.rs:14-20`). It has no check for zero, negative or off-panel values. `flush` (`:64-73`) streams `colors.len()` pixels no matter what the window size is. Possible results:

- an empty or negative rectangle programs a wrapped address;
- an off-panel rectangle is sent to the controller as is;
- a short or long buffer leaves the controller's write pointer partway through the window, or runs past it.

In a debug build, extreme coordinates overflow `i32` and panic.

### Root cause

The driver validates nothing before it touches the bus. The panel size held in `width`/`height` (`:15-16`) is only used by `screen()`.

### Fix

Prescribed by PANEL-00 §6 INV-PANEL-4. Check every condition before the first byte of a flush is sent. Compute without overflow. On any failure send no bytes. This differs from the fork, which programs the window before it checks the pixel count (PANEL-00 §9). No resolving commit exists.

### Verification

PANEL-00 `GATE-006`: off-panel, empty, negative and wrong-count cases each produce an empty wire log, and the boundary window that exactly fills the panel is accepted.

### Tracking

PANEL-00 §15 0.1.0 (draft); timing and baseline per §15 0.3.0; `PCDN-PANEL-00-008` (how errors are reported).

## ERRATA-005 — Driver offers no way to initialize the panel

**Status:** 🟡 diagnosed — fix prescribed by PANEL-00 INV-PANEL-5 (ratified 2026-12-22); no resolving commit
**First seen:** 2026-12-21
**Owning phase:** PANEL-00, [concepts](PANEL-00-CONCEPTS.md) §7; executes in PANEL-01

### Symptom

Pinned to `main` at `7cd4875`; the file is byte-identical at `4dd9029`, where the entry was first diagnosed. `St7789Display` has `new` (`platform/src/st7789.rs:25-32`), which sends nothing, and the private `set_window`. The `interface` field is private (`:14`). A consumer cannot use the driver to take the controller out of sleep, select the 16-bit pixel format its packing assumes, set the scan direction or inversion, or turn the display on. Nothing in the repository supplies those commands for it either (the driver has no in-tree consumer; evaluation "Overlap").

### Root cause

The driver was written as a flush-only sketch. `docs/releases/roadmap-pre-v0.2.md:34` marks the SPI example driver done, but BACKEND-ARCHITECTURE §G row 1 (`docs/rendering/BACKEND-ARCHITECTURE.md:89`) and TEST-STRATEGY T-06 (`docs/TEST-STRATEGY.md:17`) stay unchecked. No test or consumer ever ran it against a panel.

### Fix

Prescribed by PANEL-00 §7 INV-PANEL-5: an additive `init` that takes a delay callback and a `Copy` config struct for inversion, MADCTL and the delays (`PCDN-PANEL-00-010`, resolved 2026-12-21). `new` keeps its signature and still sends nothing (INV-PANEL-6). No resolving commit exists.

### Verification

PANEL-00 `GATE-006` asserts the init byte stream and the delay requests. `GATE-009` checks the sequence and delays against the datasheet. `GATE-011` is the bench round. A host check does not show that a panel lights.

### Tracking

PANEL-00 §15 0.1.0 (draft); timing and baseline per §15 0.3.0.

## How to add an entry

1. Assign the next monotonically increasing `ERRATA-NNN` id.
2. For a deviation, file the owning phase's §15 amendment in the same change and cite the errata in execution. For a stealth revert, record the errata before the reverting change.
3. Add an Index row, plus a stable `EOQ-NNN-ERRATA-NNN` row under Open Questions for any ⚪ or 🔴 entry.
4. On resolution, keep the entry, record the resolving commit and the actual verification, and update the status. Never delete history.
