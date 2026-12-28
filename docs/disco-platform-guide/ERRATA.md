<!--
ERRATA.md - Living errata log for the DISCO family (STM32H747I-DISCO platform
guide and the Register-Mashing Discipline it carries).
-->

# ERRATA — DISCO

**Family:** DISCO
**Phase docs:** `docs/disco-platform-guide/` (canonical entry point
[README.md](README.md)); sibling `docs/disco-*/` guides
**Governed by:** the current parent
[SBC-00 concepts document](https://github.com/iraabbott/softoboros.com/blob/ddafeb3ffb20ab4ff924b925d88ca47577f2bafb/docs/spec-before-code/docs/SBC-00-CONCEPTS.md)
(SBC-INV-7 and SBC-INV-10) and Addendum B, as adopted in
[CLAUDE.md](../../CLAUDE.md) and the
[compatibility map](../spec-index/SBC-COMPATIBILITY.md).

Activated November 14, 2026 from the pinned SBC errata template. This log
governs the DISCO platform lane, including the Register-Mashing Discipline in
`CLAUDE.md`. The simulator and test-automation surfaces keep their existing
log at [`docs/disco-test-and-debug/ERRATA.md`](../disco-test-and-debug/ERRATA.md)
(`DSIM-ERRATA-*` identifiers); nothing is moved or renumbered. Activation
records no inferred historical issues beyond the entries below.

## Status legend

| Icon | Meaning |
|---|---|
| 🟢 | resolved — fix landed and verification evidence recorded |
| 🟡 | diagnosed — root cause known and fix prescription clear |
| 🔴 | open — undiagnosed or unresolved |
| ⚪ | deviation-pending-ratification — awaiting a §15 amendment |

---

## Open Questions

*One row per ⚪ or 🔴 entry; remove it when the entry reaches 🟢 or 🟡.*

| EOQ id | Errata | Ask |
|---|---|---|
| `EOQ-007-ERRATA-009` | `ERRATA-009` | How should the example's unsound safe functions be fixed: `unsafe fn` with `# Safety` (minimal, like ERRATA-004), or claim-once ownership (like ERRATA-006's `ClaimOnce`)? And where should the D2 A8 overlay buffer live, given it overlaps CM4's RAM (ERRATA-006 correction)? |

---

## Index

| Id | Title | Status | Phase | First seen |
|---|---|---|---|---|
| `ERRATA-001` | Unsafe block hygiene rule is normative but not mechanically enforced | 🟡 fix landed for `rlvgl-platform`; example scope in ERRATA-005 | Register-Mashing Discipline rule 7 (`CLAUDE.md`) | 2026-11-14 |
| `ERRATA-002` | ARM-gated platform modules receive no Clippy coverage; a deny-by-default lint is latent | 🟡 fix landed (`10b6509`); hosted verification pending | Pre-Publish Validation Phase 1 (`CLAUDE.md`); `.github/workflows/ci.yml` | 2026-11-14 |
| `ERRATA-003` | Zephyr builds always send the second panel reset pulse | 🟡 diagnosed | DISCO Zephyr port; `platform/src/display_init.rs` | 2026-11-14 |
| `ERRATA-004` | Safe public APIs hand unchecked raw pointers to DMA engines | 🟡 items A-I implemented in the 0.3.0 line; hosted verification pending | Register-Mashing Discipline rules 3 and 7; DCB-00 §8 | 2026-11-14 |
| `ERRATA-005` | `stm32h747i-disco` example cannot pass board-target Clippy or rule 7 | 🟡 diagnosed | Register-Mashing Discipline rule 7; CREATOR BSP templates | 2026-11-14 |
| `ERRATA-009` | Safe example functions hand out aliasing `&'static mut` or write through unchecked pointers | 🔴 open | `examples/stm32h747i-disco/src/{crawl_buffers,ipc}.rs`; Register-Mashing rules 3 and 7 | 2026-11-15 |
| `ERRATA-010` | `MicCapture::process_ready` lets safe code read the bank BDMA is writing | 🟢 resolved — `9ceb640`; verified on the board 2026-11-29 | `platform/src/mic_capture.rs`; DISCO ERRATA-004; DCB-00 INV-D15 | 2026-11-29 |
| `ERRATA-008` | Audio scope draws only the newest samples; most of the trace stays flat | 🟢 resolved (bench-verified) | `examples/stm32h747i-disco/src/main.rs` (audio scope) | 2026-11-15 |
| `ERRATA-007` | Audio scope trace is flat: SAI4's kernel clock (PLL2 P) never runs | 🟢 resolved (bench-verified) | `platform/src/sai4_pdm.rs`, `mic_capture.rs`; example clock setup | 2026-11-15 |
| `ERRATA-006` | CM7 code and `rlvgl-platform` use fixed RAM the linker files assign to CM4 | 🟡 diagnosed | `examples/stm32h747i-disco/memory*.x`, `MEMORY.md`; Register-Mashing Discipline rules 1 and 4 | 2026-11-14 |

---

## ERRATA-001 — Unsafe block hygiene rule is normative but not mechanically enforced

**Status:** 🟡 diagnosed — owner disposition 2026-11-14: enforce with Clippy
**First seen:** 2026-11-14
**Owning phase:** Register-Mashing Discipline rule 7 (`CLAUDE.md`, "Unsafe
block hygiene"). No ratified DISCO phase document restates or owns the rule.
**EOQ:** `EOQ-001-ERRATA-001` — resolved 2026-11-14: the owner chose the Clippy
lint mechanism.

### Symptom

Pinned to `826b1c714cc3e7148462407d0cd957cb73a23277` (`hotfix/v0.1.9`).

Rule 7 states that every `unsafe { ... }` block or `unsafe fn` in `platform/`
and `examples/stm32h747i-disco/` MUST carry a `// SAFETY:` comment
(`CLAUDE.md:373`). Running Clippy with
`-W unsafe_code -W unsafe_op_in_unsafe_fn -W clippy::undocumented_unsafe_blocks
-W clippy::multiple_unsafe_ops_per_block -W clippy::missing_safety_doc` on
library targets reports:

| Scope | Unsafe sites | Undocumented blocks | Multi-op blocks | Missing `# Safety` docs |
|---|---|---|---|---|
| `rlvgl-platform`, `thumbv7em-none-eabihf`, features `stm32h747i_disco,dma2d,audio,sd_storage,splash,freertos` | 333 | 212 | 112 | 12 |
| `rlvgl-platform`, `x86_64-unknown-linux-gnu`, features `mock_blitter,linux_fbdev,simulator,wayland` | 94 | 28 | 11 | 0 |
| `rlvgl-core`, all host features (outside rule 7's scope; recorded for reference) | 5 | 5 | 0 | 0 |

Concentration on the STM32 target (unsafe sites / undocumented blocks):
`platform/src/stm32h747i_disco.rs` 92 / 84, `platform/src/display_init.rs`
42 / 21 (plus all 12 missing `# Safety` docs), `platform/src/dma2d.rs` 30 / 27,
`platform/src/sai.rs` 14 / 13, `platform/src/bdma.rs` 10 / 10,
`platform/src/dma_sai.rs` 10 / 10, `platform/src/qspi_flash.rs` 9 / 8.

The typed perimeter conforms: `platform/src/hwcore/dca.rs` 18 / 0,
`platform/src/hwcore/isr.rs` 5 / 0, `platform/src/hwcore/surface.rs` 3 / 0.
`unsafe_op_in_unsafe_fn` reports zero in every scope (incorrect: three sites were
reported under code E0133; see the correction in the ERRATA-002 resolution note).
The five `rlvgl-core`
sites are all in `core/src/animation.rs` (lines 239, 305, 374, 443, 556).

"Unsafe sites" is the `unsafe_code` lint count, which includes unsafe
functions, impls and attributes as well as blocks, so the undocumented share
is approximate.

### Root cause

The grep scanner in `platform/tests/discipline.rs` implements seven rules
(`raw_mmio_cast`, `raw_addr_cast`, `static_mut`, `raw_dma2d`, `fb_addr_shim`,
`compiler_fence`, `raw_dcache`; `RULES` at lines 54–100). None checks for a
`// SAFETY:` comment, and no crate enables the corresponding Clippy lints.
The only unsafe lint configured in the workspace is `#![forbid(unsafe_code)]`
in `runtime-std/src/lib.rs:11`. Rule 7 is therefore the one normative rule of
the discipline with no gate, and strict mode (`RLVGL_LINT_STRICT=1`) passes
with the rule unmet.

A second, governance-level cause: the discipline's rules exist only in
`CLAUDE.md`, and the staging plan it cites lives at an absolute path outside
this repository. No ratified phase document owns rule 7, so there is no §15
change log in which its enforcement status could have been recorded.

### Fix

Not yet prescribed; it depends on `EOQ-001-ERRATA-001`. Candidate mechanisms:

- Enable `clippy::undocumented_unsafe_blocks` (and optionally
  `clippy::multiple_unsafe_ops_per_block`) at `warn` in `platform/Cargo.toml`
  `[lints.clippy]`, so that the existing `-D warnings` gate enforces it. This
  requires ERRATA-002 to be fixed first, because the affected modules are not
  linted today.
- Add a `safety_comment` rule to `discipline.rs` with a `BASELINE` that
  shrinks, matching how the other six migration rules were staged.

Either path needs the 212 undocumented blocks on the STM32 target to be
documented or baselined. No code or lint configuration is changed by this
entry.

### Owner disposition (2026-11-14)

`EOQ-001-ERRATA-001` is resolved: rule 7 is enforced by
`clippy::undocumented_unsafe_blocks` under the existing `-D warnings` Clippy
units, on both lanes and on both the host and the board targets
(`host-clippy`, `gate-p-clippy`, `platform-stm32-clippy`,
`gate-p-clippy-stm32`). The lint is enabled with a crate-level attribute in
`platform/src/lib.rs`, not in `platform/Cargo.toml`, because that manifest is a
fingerprinted CRATES-CI package input. Every undocumented block is documented
rather than baselined; each comment states what the block accesses and why its
preconditions hold, as rule 7 asks.

**Implementation (2026-11-14).** Every unsafe block in `rlvgl-platform`
carries a `// SAFETY:` comment stating what it touches and why the access is
sound, and `platform/src/lib.rs` sets
`#![warn(clippy::undocumented_unsafe_blocks)]`, which the `-D warnings` Clippy
units make an error. Verified on the docker-vm container: zero findings on the
board target (stable 1.100.0 and nightly 1.102.0), the workspace host gate, the
extra host backends (`mock_blitter`, `linux_fbdev`, `simulator`, `wayland`) and
the platform test targets. Negative control: deleting one SAFETY comment in
`bdma.rs` fails the board gate at that block; restoring it passes. Where a
block is unsound or relies on convention, its comment says so and cites the
errata (DISCO ERRATA-004 items; cross-core breadcrumbs in SRAM4 and the
`D1_CM4` AXI share). The example crate is not covered yet: see ERRATA-005.

The second half of the original question, which ratified document owns rule 7,
is not decided by this disposition. The rule stays in `CLAUDE.md` until a DISCO
amendment takes it up.

### Verification

Reproduce the counts with the lint flags above; on resolution, the
undocumented-block count for both platform scopes MUST be zero or fully
accounted for by a recorded baseline, and the chosen gate MUST be shown to
fail when one `// SAFETY:` comment is removed (negative control), then pass
when it is restored.

Evidence for this entry was collected on 2026-11-14 with `cargo clippy --lib
--no-deps` in a Linux container (nightly 1.91, 2025-08-26). The core
default-feature count and the STM32 counts without `freertos` were also
reproduced on Windows with stable 1.96 and matched exactly.

### Tracking

- DCB-00 §9 INV-D12 (`unsafe` containment inside DCB's implementation) is
  satisfied at this revision: `platform/src/hwcore/dca.rs` has no undocumented
  block. This entry does not open a DCB deviation.
- ERRATA-002 (lint coverage of ARM-gated modules) is a prerequisite for the
  Clippy-based mechanism.
- Not covered by the measurement: the `fatfs_nostd` and `uefi` features, test
  and example targets, and `examples/stm32h747i-disco/` (in rule 7's scope but
  not yet measured).

---

## ERRATA-002 — ARM-gated platform modules receive no Clippy coverage; a deny-by-default lint is latent

**Status:** 🟡 diagnosed
**First seen:** 2026-11-14
**Owning phase:** Pre-Publish Validation Phase 1 (`CLAUDE.md`) and the `build`
job in `.github/workflows/ci.yml`

### Symptom

Pinned to `826b1c714cc3e7148462407d0cd957cb73a23277` (`hotfix/v0.1.9`).

`cargo clippy -p rlvgl-platform --lib --target thumbv7em-none-eabihf
--features stm32h747i_disco,dma2d,audio,sd_storage,splash` fails with one
error and 740 warnings. The error is the deny-by-default lint
`clippy::erasing_op` at `platform/src/display_init.rs:242`:

```rust
| ((0u32 & 0x03) << 16); // ODF
```

The expression documents the DSI PLL `ODF` field as zero; the resulting
register value is correct, so this is a lint failure, not a behavior defect.
Other lints reported in the same run that `-D warnings` would reject include
`clippy::identity_op` (22), `clippy::unnecessary_cast` (9),
`clippy::doc_lazy_continuation` (7), `clippy::too_many_arguments` (6),
`clippy::new_without_default` (5) and `dead_code` (4).

### Root cause

Phase 1 and CI both run `cargo clippy --workspace -- -D warnings` on the host
target only (`.github/workflows/ci.yml:93`). The board modules in
`platform/src/lib.rs` are gated on
`all(feature = "stm32h747i_disco", any(target_arch = "arm", target_os = "none"))`
(and `audio` / `dma2d` equivalents), so they are not compiled, and therefore
not linted, in that run. The `stm32h747i-disco` CI jobs build these modules
but do not run Clippy on them. The only target-specific Clippy runs in the
runbook are for `rlvgl-example-beetle-esp32c3` (Phase 4.6).

### Fix

Proposed, not landed:

1. Add a target Clippy step to Phase 1 and to CI:
   `RUSTFLAGS="" cargo clippy -p rlvgl-platform --lib --target
   thumbv7em-none-eabihf --features stm32h747i_disco,dma2d,audio,sd_storage,splash
   -- -D warnings`.
2. Clear the existing findings first. For `display_init.rs:242`, either drop
   the zero term and keep the field name in the comment, or express the
   fields through named constants so that no literal-zero mask remains.

The findings must be cleared before the gate is enabled, or the gate lands
red.

### Verification

The command in step 1 exits zero. As a negative control, reintroducing the
`(0u32 & 0x03) << 16` term MUST make it fail. The built CM7 image's DSI
`WRPCR` write value MUST be unchanged (`0x0100_2991` for IDF 5, NDIV 100,
ODF 0, PLLEN, REGEN) — confirm by inspection of the constant expression, or
on the bench when a flash round is authorized.

### Tracking

- ERRATA-001 depends on this entry for its Clippy-based mechanism.
- Observed while measuring ERRATA-001; reproduced on Windows (stable 1.96) and
  in a Linux container (nightly 1.91).
- Pull request 228 (`hotfix/v0.1.9`, "Fix nightly Clippy failure in button
  matrix") addresses a separate host-target Clippy failure and does not touch
  this path.

---

## ERRATA-002 resolution note (2026-11-14)

All 85 board-target Clippy findings were cleared (identical on stable 1.100.0 and
nightly 1.102.0), including `erasing_op`. A `platform-stm32-clippy` unit now runs
in `ci.yml` (`stm32h747i-disco`) and the Gate P `precommit` job, and Phase 1 of
the `CLAUDE.md` runbook lists it. Negative control: reinserting the zero ODF term
fails the unit; restoring passes. Resolving commit: `10b6509`.

Firmware comparison (CM7 release, features
`cm7,splash,desktop,dma2d,qspi_flash,sd_storage,audio`, stable 1.100.0, local
container): `.data` is identical; `.text` grew 136 bytes (173,768 to 173,904).
Rebuilt unstripped with LLVM's machine outliner disabled (it renumbers outlined
helpers whenever code moves), all 760 functions are present in both images. The
only instruction change is in `__cortex_m_rt_main` (13,796 to 13,843
instructions), which inlines the edited drawing and driver code; the
iterator, let-chain and `div_ceil` rewrites are not byte-identical by nature.
Three other functions differed only in alignment padding after their final
`pop`. No bench flash was run; that needs an authorized bench round. Hosted CI
remains pending.

Correction to ERRATA-001: its "`unsafe_op_in_unsafe_fn` reports zero" claim was
wrong; rustc reported three such sites as code E0133 (`dma2d.rs`, `dsi_cmd_mode.rs`),
now wrapped with `// SAFETY:` comments.

Found while fixing: the undeclared `zephyr` feature, filed as ERRATA-003.

---

## ERRATA-003 — Zephyr builds always send the second panel reset pulse

**Status:** 🟡 diagnosed — fix landed (CRATES-CI-00 §15 0.1.38); Zephyr bench check pending
**First seen:** 2026-11-14
**Owning phase:** DISCO Zephyr port (`docs/disco-zephyr-guide/`); `platform/src/display_init.rs`

### Symptom

Pinned to `10b6509`. `init_full_adapted_cmd` in `platform/src/display_init.rs`
guards the second `pulse_panel_reset()` with `#[cfg(not(feature = "zephyr"))]`.
The adjacent comment says a second pulse corrupts the FT5336 touch sensor
(registers respond but `TD_STATUS` stays zero), and that the guard keeps it off
Zephyr builds. `rlvgl-platform` declares no `zephyr` feature, so the condition is
always true. The example's `zephyr = []` feature in
`examples/stm32h747i-disco/Cargo.toml` does not forward to `rlvgl-platform`, and
`zephyr_entry.rs` calls `display_init::init_full_adapted_cmd`, so Zephyr builds
send the second pulse. Not observed on the bench; derived from source.

### Root cause

The feature check names a feature of the example crate, not of the crate that
compiles the check. Before `10b6509` rustc reported it only as the
`unexpected_cfgs` warning on the board target, which no gate linted (ERRATA-002).
`10b6509` keeps the behavior and allows that lint on the function, citing this
entry.

### Fix

Proposed: declare `zephyr = []` in `platform/Cargo.toml`, forward it from the
example (`zephyr = ["rlvgl-platform/zephyr"]`), and remove the lint allowance.
`platform/Cargo.toml` is a fingerprinted package input in
`scripts/crates_ci_workspace_contexts.json`, so the change needs its own
CRATES-CI §15 admission first.

### Verification

With the fix, a Zephyr build sends one reset pulse and FT5336 `TD_STATUS`
reports touches. That needs an authorized bench round. Bare-metal builds must
keep both pulses.

Implemented 2026-11-14 after the owner accepted the fix: `rlvgl-platform`
declares `zephyr`, the example forwards it, and the lint allowance is gone.
With `zephyr` enabled, rustc reported `pulse_panel_reset` and its GPIOG
constants as never used. That is compiler evidence the second pulse is
compiled out; without `zephyr` the call remains. Those items are now built
only without `zephyr`. Board-target Clippy with `-D warnings` passes with and
without `zephyr` on stable 1.100.0 and nightly 1.102.0 (docker-vm, local).
The Zephyr bench round is still outstanding.

Correction, 2026-12-24: the fix above left `rlvgl-creator`'s APP-05e template
emitting `zephyr = []`, so a generated Zephyr project would not have enabled
the platform feature. Test `app_05e_h747_zephyr_feature_graph_matches_reference`
failed in Gate P unit `gate-p-creator-tests` on both lanes at `bb0eca0`, and on
the original candidate. `c10a17b` makes the template match the reference
manifest; the unit passes on both lanes at `c10a17b` (CI image, local).

### Tracking

Found while fixing ERRATA-002 (`10b6509`). Related: the FT5336 note in
`display_init.rs` and the Zephyr port guide.

## ERRATA-004 — Safe public APIs hand unchecked raw pointers to DMA engines

**Status:** 🟡 diagnosed — items A to I implemented in the 0.3.0 line (item I per
DCB-00i); hosted CI verification pending
**First seen:** 2026-11-14
**Owning phase:** Register-Mashing Discipline rule 3 (DMA as ownership transfer)
and rule 7 (`CLAUDE.md`); DCB-00 §8 (engine submission contract) for the typed
successors
**EOQ:** `EOQ-002-ERRATA-004` — resolved 2026-11-14: the owner approved the
minimal API change as proposed. `EOQ-003-ERRATA-004` — resolved 2026-11-14:
the owner approved the 0.3.0 cascade, admitted by CRATES-CI-00 §15 0.1.33.

### Symptom

Pinned to `e17e6cc`. Found while documenting unsafe blocks for ERRATA-001. Six
public, safe entry points in `rlvgl-platform` let safe code point a DMA engine
at arbitrary memory. Safe Rust that passes a dangling, misaligned, too-small or
otherwise-borrowed pointer gets undefined behavior with no `unsafe` at the call
site:

| # | API | What the hardware does with the pointer |
|---|---|---|
| A | `bdma::BdmaSai4Rx::configure(&mut self, periph_addr: u32, buf0: *mut u16, buf1: *mut u16, buf_bytes: usize)` | BDMA writes `buf0`/`buf1` circularly until `stop()`; reads `periph_addr` |
| B | `dma_sai::DmaSai1Tx::configure(&mut self, periph_addr: u32, buf0: *const u8, buf1: *const u8, buf_bytes: usize)` | DMA1 reads `buf0`/`buf1` circularly until `stop()` and writes `periph_addr` |
| C | `dma2d::Dma2dBlitter::fill_raw(&mut self, dst: *mut u8, dst_stride, width, height, color, fmt)` | DMA2D writes the `dst` rectangle |
| D | `dma2d::Dma2dBlitter::blit_raw(&mut self, src: *const u8, src_stride, dst: *mut u8, dst_stride, width, height, fmt)` | DMA2D reads `src`, writes `dst` |
| E | `dma2d::Dma2dBlitter::start_blend_a8_color` and `blend_a8_color(&mut self, a8_src: *const u8, width, height, fg_color, dst: *mut u8, dst_stride)` | DMA2D reads `a8_src`, read-modify-writes `dst`; `start_…` returns before the transfer finishes |
| F | `dma2d_draw::Dma2dOverlayCtx` public fields `fb: *mut u8` and `dma2d: Option<*mut Dma2dBlitter>` | every safe drawing method writes through `fb` and dereferences `dma2d` |

A seventh item is a documentation gap only: `compositor::Compositor::restore`
is already `unsafe`, but its `# Safety` covers `back_buffer` and not the
`pristine_addr` given to `Compositor::new`, which `restore` also reads.

Checked and not affected: `Stm32h747iDiscoDisplay::set_back_buffer` only
stores an address, and every write through it goes via an `unsafe fn` whose
`# Safety` covers it; the QSPI `addr` parameters are flash offsets, not memory
pointers; `fill_engine_raw` and `blit_engine_raw` are `pub(crate)`.

### Root cause

These entry points predate the typed DMA ownership API (`InFlight<'dma, T>`,
`DcaBuf`, `DcaDoubleBuf`) that rule 3 and DCB-00 introduced. DCB grandfathered
the existing raw call sites (INV-D10) and closed the DMA2D destination retrofit
with deferral (DCB-03-A), but the raw functions stayed `pub fn` rather than
`pub unsafe fn`, so their obligations never reached callers.

### Fix (proposed minimal API change)

Close the soundness gap without redesigning anything: move each obligation to
the caller with `unsafe` and a `# Safety` section, keep every name, parameter
and behavior, and leave the typed DCB path as the safe alternative.

1. **A and B:** `pub fn configure` becomes `pub unsafe fn configure`. `# Safety`:
   `buf0` and `buf1` must each be valid for `buf_bytes`, aligned for 16-bit
   transfers and in memory the engine can reach (SRAM4 for BDMA; AXI/D2 SRAM or
   SDRAM for DMA1); they must stay valid until `stop()` returns, and the CPU may
   touch only the bank the engine is not targeting (`current_target()`);
   `periph_addr` must be the SAI data register (`tx_data_register_addr()` or its
   SAI4 equivalent).
2. **C, D and E:** the four functions become `pub unsafe fn`. `# Safety`: `src`
   and `dst` must be valid for `stride × height` bytes in the stated pixel
   format and reachable by DMA2D, and must not be accessed by the CPU until the
   transfer completes: for `fill_raw`, `blit_raw` and `blend_a8_color` that is
   when the call returns; for `start_blend_a8_color` it is when
   `poll_complete()` (or `is_complete()`) first reports completion.
3. **F:** `fb` and `dma2d` become private. Add `pub unsafe fn new(fb: *mut u8,
   fb_stride: u32, fb_w: u32, fb_h: u32, dma2d: Option<*mut Dma2dBlitter>) ->
   Self` whose `# Safety` requires `fb` to cover `fb_stride × fb_h` writable
   bytes and `dma2d` to stay valid for the context's lifetime, plus read-only
   accessors `fb()` and `has_dma2d()`. `eor_gated`, `eor_wait_cycles` and the
   geometry fields stay public.
4. **G:** extend `Compositor::restore`'s `# Safety` to cover `pristine_addr`. No
   signature change.

Call sites that change (each gains an `unsafe` block with a `// SAFETY:`
comment stating why its pointers satisfy the new contract):

- `platform/src/audio_player.rs` (A/B: `self.dma.configure`) and
  `platform/src/mic_capture.rs` (`self.bdma.configure`);
- `platform/src/dma2d_draw.rs` (`fill_raw`, `blend_a8_color`);
- `examples/stm32h747i-disco/src/star_crawl.rs` (four calls) and
  `event_overlay.rs` (one call).

`Dma2dOverlayCtx` is never constructed in the tree; the example only receives
it by `&mut`, so item F changes no in-tree caller.

**Version impact.** Items 1 to 3 are breaking for `rlvgl-platform` users
outside this repository. Under Cargo's 0.x rules the next release of
`rlvgl-platform` must be 0.3.0, and every crate that depends on it in the
publish order (`rlvgl` and the example and consumer crates) needs its
dependency requirement updated. Those manifest and version changes need a
CRATES-CI §15 admission before implementation.

**Version cascade (correction, 2026-11-14).** The version-impact paragraph
above understated the release. The root crate re-exports `rlvgl_platform`,
`rlvgl_ui` and `rlvgl_widgets` (`src/lib.rs:28-30`); `rlvgl-widgets`' public
API implements and uses platform types (`effect::Effect`, `blit::Surface`,
`blit::Blitter`); and `rlvgl-ui` re-exports `rlvgl-widgets` types
(`ui/src/lib.rs:65-70`). A new major of `rlvgl-platform` therefore breaks all
three, so `rlvgl-widgets`, `rlvgl-ui` and `rlvgl` must also go to 0.3.0, and the
published apps `rlvgl-app-demo` and `rlvgl-app-disco-demo` need new versions for
their requirement updates. Unpublished examples and consumers use path
dependencies or `0.2` requirements that move with them. This cascade was not
part of the approved proposal and is asked separately as `EOQ-003-ERRATA-004`.
The source-level API change does not depend on the version numbers.

**Implementation status (2026-11-14).** Implemented: C, D and E (E also
covers `start_blend_a8_column`, missed by the first scan; same treatment), F,
G, and the five example call sites. Also implemented without an API change:

- **H.** `Dma2dBlitter`'s safe `Blitter::fill`/`blit`/`blend` computed DMA2D
  addresses from an unchecked `Rect` (negative or oversized origins put
  `ptr.add` and the transfer outside the borrowed `Surface`). A private
  `span_offset` check now skips any request whose rectangle does not fit; valid
  requests are unchanged, and `wait` returns at once when nothing started.

Proposed only:

- **I.** The typed DCB path `start_fill_typed` / `start_blit_typed` also does
  not bounds-check `area` / `dst_pos`, and `start_blit_typed` takes an unchecked
  raw `src`. Its old comments called out-of-bounds input "a caller bug, not
  unsafety"; they now state the gap. Clippy's deny-by-default
  `not_unsafe_ptr_arg_deref` is allowed on `start_blit_typed` with a comment
  citing this item. The fix (bounds handling and the `InFlight` result for
  rejected input) is a DCB-00 §8 decision, asked as `EOQ-005-ERRATA-004`.
  The owner accepted "skip, like item H" on 2026-11-14, but it cannot be
  implemented as stated: `event_overlay.rs` waits for the DMA2D
  transfer-complete interrupt (`sync.take_complete()`), and a skipped request
  raises none, so the overlay would stall. Re-asked with two workable options:
  (a) assert that the rectangle fits and panic otherwise, as slice indexing
  does, documented under `# Panics` (no signature change); (b) return
  `Result<InFlight, BorrowedForDma>`, giving the borrow back on rejection
  (breaking; two in-tree callers). Recommended: (a).
  **Resolved 2026-11-14 (owner: option (a); DCB-00i) and implemented.** Both
  typed calls check the rectangle against the borrowed back buffer with the
  same `span_offset` check as item H and panic if it does not fit, so the engine
  is never armed for it; signatures are unchanged.
  `start_blit_typed` is `pub unsafe fn` with `# Safety` covering `src`, and the
  Clippy allowance is gone. Correction: it did have an in-tree caller, the star
  crawl's private `typed_blit` helper, itself a safe fn taking raw pointers; it
  is now `unsafe fn` with `# Safety`, and its eight call sites carry `SAFETY`
  comments. New compile-fail fixture `i_start_blit_typed` (E0133) passes on both
  lanes; with `start_blit_typed` made safe again it compiles and the fixture
  fails (negative control). Board Clippy and the CM7 release build pass on
  stable 1.100.0 and nightly 1.102.0 (docker-vm, local). Bench, 2026-11-15
  (`dd6588c`): the star crawl, which runs every blit through the changed
  `typed_blit`, toggles on and off over serial and presents 51 frames in 8 s
  with no fault.

A and B, after `EOQ-004-ERRATA-004` (resolved 2026-11-14: the owner chose
`'static` buffers): both `configure` functions are `pub unsafe fn` with
`# Safety` sections. `MicCapture::init` now takes `&'static mut [u16]` banks and
owns them for as long as BDMA may write them; samples are read through the new
`MicCapture::process_ready`, so callers no longer need their own view of the
banks. `AudioPlayer` needed no change: its `new` is already `unsafe` under DCB-00
INV-D13, which covers the `configure` call.

Stopgap, against the owner's direction of 2026-11-14 that memory used for DMA
should be allocated and managed rather than made unsafe at each use: the
example still creates the two `'static` banks once from fixed SRAM4 addresses
inside an `unsafe` block. A managed SRAM4 allocator is proposed separately; it
replaces that block without changing `MicCapture`'s API. **Removed 2026-11-14
(ERRATA-006 stage A):** the banks come from `ClaimOnce` in a linker-placed
`.sram4_dma` section; `MicCapture`'s API is unchanged.

The discipline scanner's `static_mut` rule matched the lifetime in
`&'static mut T`; the matcher now skips it, with a test that keeps real
`static mut` items flagged (negative control: the old matcher fails the new
test and flags `mic_capture.rs`).

Verification so far (docker-vm container, local): board-target Clippy with
`-D warnings` passes on stable 1.100.0 and nightly 1.102.0; the CM7 firmware
builds; host workspace Clippy and tests pass.

Compile-fail coverage: `scripts/arm_compile_fail.py` checks fixtures in
`platform/tests/arm_compile_fail/` as `no_std` libraries for
`thumbv7em-none-eabihf` (host trybuild cannot build the ARM-only API). Calls to
items A to E and `Dma2dOverlayCtx::new` without `unsafe` fail with E0133, writing
the private `fb` field fails with E0616, and `MicCapture::init` with local
buffers fails with E0597; a positive-control fixture using every API correctly
compiles. All 11 pass on stable 1.100.0 and nightly 1.102.0. Negative control:
against the pre-change platform at `826b1c7`, nine expect-error fixtures compile
and `f_overlay_new` fails differently (E0599, no such constructor), so each can
fail. The runner is a both-compilers unit in `ci.yml` (`stm32h747i-disco`) and in
the Gate P `precommit` job.

**Not proposed here.** Retiring the raw functions in favor of the typed
`InFlight`/`DcaBuf` API is the right long-term fix and belongs to a DCB
amendment (DCB-03-A's reopen trigger).

### Verification

- A compile-fail (trybuild) case per item shows a call without `unsafe` no
  longer compiles; each must be shown to compile before the change (negative
  control).
- The existing DMA2D, audio and microphone paths compile on both lanes with no
  behavior change: same firmware `.text` apart from the inlined call sites.
- `clippy::undocumented_unsafe_blocks` passes on the new call-site blocks.

### Tracking

Found during ERRATA-001 (rule 7) work. The unsafe blocks inside items A and B
already carry SAFETY comments that cite this entry. Related: DCB-00 INV-D9,
INV-D10, DCB-03-A.

---

## ERRATA-005 — `stm32h747i-disco` example cannot pass board-target Clippy or rule 7

**Status:** 🟡 diagnosed
**First seen:** 2026-11-14
**Owning phase:** Register-Mashing Discipline rule 7 (scope includes
`examples/stm32h747i-disco/`); CREATOR BSP generator templates

### Symptom

Pinned to `54880ff`. `cargo clippy --target thumbv7em-none-eabihf -p
rlvgl-example-disco --bin rlvgl-stm32h747i-disco --features
cm7,splash,desktop,dma2d,qspi_flash,sd_storage,audio` fails with 202 errors,
all `clippy::erasing_op` (deny by default), all in the generated
`examples/stm32h747i-disco/src/bsp/cm7/pac.rs`. With
`clippy::undocumented_unsafe_blocks` enabled the example reports 694 sites: 510
in the same generated `pac.rs` and 184 hand-written (`main.rs` 118,
`star_crawl.rs` 36, `config_menu.rs` 10, `crawl_buffers.rs` 5,
`audio_scope.rs` 4, `event_overlay.rs` 4, `sys_info.rs` 4, `ipc.rs` 3).
No CI unit runs Clippy on the example's target, so neither is gated.

### Root cause

`pac.rs` is emitted by `rlvgl-creator`'s BSP templates, which write zero-valued
register fields as `(0 & mask) << shift` and emit raw register blocks without
SAFETY comments. The hand-written sites predate rule 7.

### Fix

Proposed, in order: (1) fix the CREATOR BSP template to omit zero-valued field
terms and to emit a `// SAFETY:` comment per generated block, then regenerate
`pac.rs` (CREATOR family; its errata log owns the template change); (2) document
the 184 hand-written sites; (3) add a board-target Clippy lane unit for the
example and enable `clippy::undocumented_unsafe_blocks` in it, as done for
`rlvgl-platform` under ERRATA-001.

**Finding, 2026-11-15: the checked-in BSP is not plain generator output.**
Regenerating with the example's own `gen-bsp.sh` options (template unchanged)
and formatting the result differs from the checked-in
`src/bsp/cm7/pac.rs` by about 7,250 lines (cm4 similar). The checked-in file
carries hand edits made during bring-up: for example its `init_clocks` body is
`/* disabled for bring-up */`, where the generator emits the full `.ioc` clock
setup; it also predates two later template changes (`37e8c1b`, `3b4bb1c`).
Step (1) as written, "fix the template, then regenerate", would therefore
re-enable clock code and drop bring-up edits. Re-measured at `b146626`:
350 Clippy errors in `pac.rs` (202 `erasing_op`, 142 `identity_op`, from
literal arithmetic such as `let shift = 0 * 2;` and `(0u32 & 0xF) <<`), 572
undocumented unsafe blocks in `pac.rs`, and in hand-written files about 70
other Clippy findings and 164 undocumented unsafe blocks (`main.rs` 93,
`star_crawl.rs` 41, `sys_info.rs` 6, `crawl_buffers.rs` 5, `audio_scope.rs` 5,
`ipc.rs` 4, `event_overlay.rs` 4, `config_menu.rs` 1). `telemetry.rs`'s three
findings are fixed (`423d197`). How to treat the checked-in BSP was asked as
`EOQ-006-ERRATA-005`; resolved 2026-11-15 (owner): fix it in place, keeping the
bring-up hand edits, and fix the template for future output (CREATOR
ERRATA-003). Done: both `pac.rs` files now pass board Clippy and have a
`SAFETY` comment on every `unsafe` block; the CM7 and CM4 images build.

### Verification

The example's board-target Clippy with `-D warnings` and the rule-7 lint
passes on both lanes, with a negative control as in ERRATA-001.

### Tracking

Split from ERRATA-001 (rule 7) so the platform fix could land. Related:
ERRATA-002 (board-target Clippy coverage), CREATOR ERRATA-001 (same generator).

---

## ERRATA-006 — CM7 code and `rlvgl-platform` use fixed RAM the linker files assign to CM4

**Status:** 🟡 diagnosed — stages A and B landed and bench-checked; Zephyr's five
literals remain (Zephyr links with its own script); hosted CI pending
**First seen:** 2026-11-14
**Owning phase:** `examples/stm32h747i-disco/memory.x`, `memory_cm4.x` and
`MEMORY.md`; Register-Mashing Discipline rules 1 and 4 (`CLAUDE.md`)

### Symptom

Pinned to `40b8c13`. `memory.x` and `memory_cm4.x` give all of D3 SRAM4
(`0x3800_0000`, 64 KB) and the `D1_CM4` AXI slice (`0x2406_0000`, 128 KB) to
CM4, and `MEMORY.md` says the same. CM7 code nevertheless uses fixed addresses
in both, from about 160 literals in six example files, the FreeRTOS C shims and
`rlvgl-platform`:

| Range | Used by | Use |
|---|---|---|
| `0x3800_0000`–`0x07FF` | example (`main.rs`, `config_menu.rs`, `freertos_entry.rs`, `zephyr_entry.rs`, `sys_info.rs`), `freertos/src/ffi_shims.c`, `rlvgl-platform` (`stm32h747i_disco.rs`, `0x3800_0100`+) | debug breadcrumbs read with probe-rs |
| `0x3800_0800`–`0x0FFF` | example `main.rs` | BDMA microphone PDM banks (BDMA reaches only SRAM4) |
| `0x3800_1000`–`0x186F` | example `main.rs` | CPU PCM scratch, 1,080 `i16`, re-created as a slice on every poll |
| `0x3800_1C00`–`0x1C8F` | example `cpu_stats.rs` | CPU and engine statistics |
| `0x2407_0000`–`0x0134` | `rlvgl-platform` (`stm32h747i_disco.rs`), read by example `main.rs` | LTDC/DSI diagnostic breadcrumbs |

No current collision in SRAM4 or `D1_CM4`: the CM4 image keeps its data in
D2 SRAM (`0x3000_0000`, 256 KB) and places nothing there.

**Correction, 2026-11-15: there is a collision in D2 SRAM.** The CM7 overlay
code uses an A8 staging buffer at `0x3000_0000` (`A8_BUF` in
`event_overlay.rs`, 100,320 bytes, and `star_crawl.rs`, 288,000 bytes, up to
`0x3004_6500`). `memory_cm4.x` places CM4's `RAM` (its `.data`, `.bss` and
stack) at `0x3000_0000`, 256 KB. When the paired CM4 image runs (the CM7
publishes `evt_frame_rendered` so the CM4 can leave its startup wait), CM7
overlay drawing overwrites live CM4 memory. The CM7 `memory.x` declares no D2
region besides `MAILBOX`. Not yet fixed; it needs a region decision (move the
A8 buffer, or carve it out of CM4's RAM in both linker files). `WIFI-TELEMETRY.md` documents
CPU statistics at `0x3800_0800`+, which is stale: the code uses `0x3800_1C00`+,
and `0x0800` holds the PDM banks.

### Root cause

The addresses grew as bring-up breadcrumbs without a linker-level owner, so the
ownership the linker files state and the ownership the code assumes diverged.
The library case is the serious one: `rlvgl-platform`'s DISCO module writes
fixed addresses in RAM that a downstream firmware's own linker may have given to
live data.

### Fix

Owner direction 2026-11-14: memory used for DMA is allocated and managed rather
than made unsafe at each use; SRAM4 is split into named regions; breadcrumbs
become one typed telemetry block. Stages:

- **A (this change):** the linker files declare the CM7 regions at the
  addresses in use (telemetry, DMA, scratch, statistics in SRAM4; a diagnostic
  window in `D1_CM4`), and CM4 keeps the rest. A `ClaimOnce` primitive in
  `rlvgl-platform::hwcore` hands out a `'static` buffer exactly once from a
  linker-placed region; the PDM banks and PCM scratch use it, which removes the
  example's last ERRATA-004 stopgap and the per-poll PCM slice.
- **B (next, needs an admission):** one `#[repr(C)]` telemetry block per
  region at the same addresses, replacing the literals, and a feature that the
  example enables for `rlvgl-platform`'s fixed-address diagnostics, so
  downstream firmware no longer gets them by default. The feature is a manifest
  change (CRATES-CI admission).

### Verification

Stage A: the CM7 and CM4 images link with the new regions and the placement
assertions; the buffers land at `0x3800_0800` and `0x3800_1000`; board Clippy
and the CM7 build pass on both lanes; a host test shows a second claim fails,
with a negative control. A bench round shows the audio scope still works.

Stage B, example part (2026-11-15): a new `src/telemetry.rs` defines `Slot`,
one 32-bit word whose address is checked against the reserved regions
(`D3_TELEM`, `D3_STATS`, `D1_DIAG`) at compile time for constants, with safe
volatile `write`/`read`; the single `SAFETY` argument lives there. About 120
literals in `main.rs`, `config_menu.rs`, `cpu_stats.rs`, `freertos_entry.rs`
and `sys_info.rs` now use it, at unchanged addresses; 81 `unsafe` blocks that
held only telemetry accesses (and their now-false `SAFETY` comments) are
gone, and 53 stale `rlvgl-discipline` opt-out markers with them. The FreeRTOS C
shim keeps its two assembly stores, documented against the module. Out of
scope: `zephyr_entry.rs` (5 literals) is built into Zephyr's image, whose
linker script does not reserve these regions. Two existing overlaps are
recorded in the module rather than moved, since tooling reads them:
`0x3800_0640`/`0x0644` (LTDC status and event count vs. `config_menu` touch
X/Y) and `0x3800_0664` (boot progress marker vs. `config_menu` last X).
Verified: the bare-metal `audio` and `audio,cpu_stats,qspi_flash,sd_storage`
builds and the FreeRTOS build compile; the remaining `unused_unsafe` warnings
(12 in `main.rs`, 3 in `touch_i2c.rs`) predate the change. Bench, 2026-11-15
(owner-driven session; image with `sd_storage`): boot marker `A11C_0022` at
`0x3800_0300`, `1C1C_0001` at `0x0600`, tick count rising at `0x0608`,
framebuffer addresses at `0x0620`/`0x0624`, dump tick at `0x06F4`; the scope,
opened through playit taps, captures (BDMA counter moving, PCM samples changing).

Stage B, library part (2026-11-14, CRATES-CI-00 §15 0.1.41): all 35
fixed-address diagnostic writes in `rlvgl-platform`'s `stm32h747i_disco.rs` go
through one private `diag::put`, which writes only with the new `disco_diag`
feature; the DISCO example enables it. Two `unsafe` blocks that held only those
writes are gone; the remaining ones keep a corrected `SAFETY` comment (register
reads only). Board Clippy with and without `disco_diag`, the strict discipline
scanner and the CM7 release build pass on both lanes (docker-vm, local).

Bench round, 2026-11-15 (owner-authorized; CM7 release image `cm7,dma2d,splash,desktop,audio`
from `dd6588c`, flashed with probe-rs 0.32.0 through the ST-Link V3, then
reset). The board boots and the main loop runs (serial `STAT` advancing). With
`disco_diag` the diagnostic words sit at their documented addresses: boot
breadcrumbs `B007_0001`..`0004` at `0x3800_0100`, the `D1A6_0000` sentinel at
`0x2407_0000`, the `AA55_AA55` done marker at `0x2407_0064` and the LTDC block
from `BEEF_0002` at `0x2407_0120`. With the audio scope open, BDMA channel 1
points at the claimed banks (`CM0AR = 0x3800_0800`, `CM1AR = 0x3800_0C00`,
`CNDTR = 512`) and the banks and PCM scratch hold the claim's zero
initialization, so the stage A placement is correct on hardware. The scope's
flat trace has a separate, pre-existing cause (ERRATA-007).

Stage A evidence (docker-vm, local, 2026-11-14): `ClaimOnce` host tests pass
on stable 1.100.0 and nightly 1.102.0; with the claim guard removed the test
fails (negative control). Strict discipline scanner, platform board Clippy and
host Clippy pass on both lanes. The CM7 release image with `audio` links on
both lanes with `.sram4_dma` (2,048 bytes) at `0x3800_0800` and
`.sram4_scratch` (2,160 bytes) at `0x3800_1000`; the CM7 image without `audio`
and the CM4 image link. The bench round is not done.

Correction, 2026-12-24: stage A's `ClaimOnce` took its flag from
`core::sync::atomic` and called `swap`, which does not exist on targets
without atomic read-modify-write. `rlvgl-platform` therefore did not build for
`riscv32imc-unknown-none-elf`: Gate P units `gate-p-supplement-07` and `-09`
(check and Clippy of `rlvgl-example-beetle-esp32c3 --features esp_hal`) failed
on both lanes at `bb0eca0`, and on the original candidate. The stage A evidence
above covered only the host and the STM32 board target. `c4e05e5` takes the
flag from `portable-atomic`, as `hwcore::isr` does. At `c10a17b` both units
pass on both lanes, the host tests pass, and the CM7 release firmware builds
(CI image, local).

### Tracking

Found while reviewing the "unmanaged DMA memory" limitation in the v0.3.0
release record. Related: ERRATA-004 (the PDM stopgap), ERRATA-005 (about 80 of
its hand-written unsafe sites are these literals).

---

## ERRATA-007 — Audio scope trace is flat: SAI4's kernel clock (PLL2 P) never runs

**Status:** 🟢 resolved 2026-11-15 — PLL2 P requested at 150 MHz; bench-verified
**First seen:** 2026-11-15
**Owning phase:** `platform/src/sai4_pdm.rs`, `platform/src/mic_capture.rs`;
the DISCO example's clock setup (`examples/stm32h747i-disco/src/main.rs`)

### Symptom

Bench, 2026-11-15, CM7 image from `dd6588c`, read-only probe reads with the
audio scope open and drawing (`R:2521us scope`): the scope trace is flat with
no noise. BDMA channel 1 is enabled (`CCR = 0x0000_A5A7`) but `CNDTR` stays at
512 and `BDMA_ISR` is 0 across reads; SAI4 block A is enabled with DMA
requests (`CR1 = 0x025B_0081`) but `SR = 0` (receive FIFO empty), so no frame
is ever received and the PDM banks keep their zero initialization.
`RCC_D3CCIPR = 0x0020_0000` selects PLL2 P for SAI4 (as `mic_capture.init(.., 1,
..)` requests). `RCC_CR = 0x3303_F1A5`: PLL1 and PLL3 on and ready, PLL2ON
(bit 26) and PLL2RDY (bit 27) clear. `RCC_PLLCFGR = 0x0127_022C`: DIVR2EN set,
DIVP2EN (bit 19) clear.

### Root cause

SAI4 has no kernel clock. The example's HAL clock setup requests only PLL2's R
output (`pll2_r_ck(150.MHz())`, `main.rs`); nothing enables PLL2's P output,
and at the time of the reads PLL2 itself is off. Not caused by the 0.3.0
changes: none touch RCC, and the BDMA and SAI4 setup reads back as intended.
Why PLL2 is off although the HAL configured its R output is not yet known;
nothing in the tree writes PLL2ON.

### Fix

Owner approved 2026-11-15. The example's HAL clock setup now requests
`pll2_p_ck(150.MHz())` beside the existing `pll2_r_ck(150.MHz())`. 150 MHz is
what both audio paths assume: SAI4 PDM bit clock = 150 MHz / (2 × 37) =
2.03 MHz (MP34DT05 range 1.2 to 3.25 MHz), and SAI1 playback's MCLK comment.
Why PLL2 was off: with only the R output requested, PLL2's R divider was set
(`DIVR2EN`) but PLL2 was never switched on; with P requested it is. This
matches the HAL turning a PLL on only for a requested P output; the HAL source
was not checked.

### Verification

With the scope open, `CNDTR` cycles, BDMA half/full-transfer flags set, the
PDM banks fill with a dense bit pattern, and the trace shows noise.

Bench, 2026-11-15 (owner-authorized round; CM7 release image with the fix):
after boot `RCC_CR = 0x3F03_F1A5` (PLL2ON and PLL2RDY set), `PLLCFGR =
0x012F_022C` (DIVP2EN set), PLL2 = 25 MHz / 13 × 156 / 2 = 150 MHz. With the
scope open: BDMA `CNDTR` changes on every read, `ISR = 0x70` (half and full
transfer), the current-target bit alternates, the PDM banks change between reads,
the PCM scratch holds small signed samples, and the owner's photo shows
microphone noise on the trace. Negative control: the previous image (without
the P output) on the same board left PLL2 off and the counter fixed at 512.
Not tested: SAI1 playback, which assumes the same clock.

Observation, not a defect of this entry: each frame draws only the samples that
arrived since the previous frame (one or two banks, about 128 to 256 of 720
points), so the right part of the trace stays at zero.

### Tracking

Found during the ERRATA-006 bench round. Related: ERRATA-004 (A, B and the
`MicCapture` API), ERRATA-006 (buffer placement, verified correct on the same
round).

---

## ERRATA-008 — Audio scope draws only the newest samples; most of the trace stays flat

**Status:** 🟢 resolved 2026-11-15 — rolling sample window; owner confirmed on the bench
**First seen:** 2026-11-15
**Owning phase:** `examples/stm32h747i-disco/src/main.rs` (audio scope loop)

### Symptom

After ERRATA-007, the scope responds to sound (clapping, a whistle shows a near
sine) only on the left part of the trace; the right part stays flat. Owner
observation, 2026-11-15.

### Root cause

The loop appended decimated samples to a 720-point buffer and, at each render,
zero-filled everything after the samples received since the previous frame,
then reset the count. One or two PDM banks (128 samples each after ÷64
decimation) arrive per frame, so only about 128 to 256 of 720 points carried
audio. Hidden until ERRATA-007 because the scope had no input at all.

### Fix

The 720 points are a rolling window of the most recent samples: new samples
shift in at the right and older ones move left, so every frame draws real
audio (about the last 23 ms at the 31.7 kHz output rate). The window is
cleared when the scope opens; the zero-fill and the count are removed.

### Verification

Bench, 2026-11-15: CM7 release image (`audio`, `sd_storage`), scope opened
through playit taps, render about 2 ms per frame as before; the owner confirmed
the whole trace is live. Builds and formatting clean.

### Tracking

Found while verifying ERRATA-007.

---

## ERRATA-009 — Safe example functions hand out aliasing `&'static mut` or write through unchecked pointers

**Status:** 🔴 open — found while writing rule-7 `SAFETY` comments; fix needs `EOQ-007-ERRATA-009`
**First seen:** 2026-11-15
**Owning phase:** `examples/stm32h747i-disco/src/crawl_buffers.rs`, `ipc.rs`;
Register-Mashing Discipline rules 3 and 7 (`CLAUDE.md`)

### Symptom

Pinned to `17026da`. Safe public functions in the DISCO example rely on caller
discipline that the type system does not enforce:

| Function | Problem |
|---|---|
| `crawl_buffers::build_star_crawl_window` | Builds three `&'static mut [u8]` from fixed SDRAM at `0xD100_0000` on every call; a second call while the first window lives aliases them. Its doc asks the caller not to activate another effect sharing the region. |
| `crawl_buffers::frame_scratch_surface` | Returns a `Surface<'static>` over a fresh `&'static mut [u8]` at a fixed SDRAM address on every call; two live surfaces alias. |
| `crawl_buffers::rotate_frame_to_portrait` | Writes through the caller's raw `dst: *mut u8` with no length; any caller can write outside the framebuffer. |
| `ipc::cmd_queue`, `ipc::evt_queue` | Return a fresh `&'static mut` to the cross-core mailbox on every call; calls alias each other, and the CM4 accesses the same memory concurrently, which a Rust `&mut` does not permit. |

### Root cause

These predate rule 7 and the ownership types: they wrap fixed-address memory
in safe signatures. The same pattern ERRATA-004 removed from `rlvgl-platform`.

### Fix

Owner decision `EOQ-007-ERRATA-009`. Options: (a) `unsafe fn` with `# Safety`
for each, callers document their use (minimal, like ERRATA-004); (b) ownership
by construction: `ClaimOnce` for the SDRAM regions and a bounded destination
type for the rotation, and atomics or volatile access (not `&mut`) for the
shared mailbox (larger). The D2 A8 buffer's overlap with CM4 RAM (ERRATA-006
correction) is decided alongside.

### Verification

After the fix, no safe function in the example can produce aliasing mutable
references or write outside its buffer; an ARM compile-fail fixture shows the
old safe calls no longer compile (if option (a)).

### Tracking

Found during DISCO ERRATA-005 (rule-7 comments). Related: ERRATA-004,
ERRATA-006.

---

## ERRATA-010 — `MicCapture::process_ready` lets safe code read the bank BDMA is writing

**Status:** 🟢 resolved — fix `9ceb640` (2026-11-29); host tests and bench round 2 recorded under Verification
**First seen:** 2026-11-29, reviewing the 0.3.0 handoff at `af18d82`
**Owning phase:** `platform/src/mic_capture.rs`; DISCO ERRATA-004 (bank
ownership); DCB-00 §6 INV-D15 (live `CT` re-check)

### Symptom

Pinned to `af18d82`. ERRATA-004 moved the PDM banks into `MicCapture` so that
"the CPU may touch only the bank the engine is not using". But
`process_ready(idx, pcm_out)` is a safe `pub fn` that filters bank `idx`
without checking it. A caller passing the bank named by BDMA's `CT` bit reads
memory BDMA is writing at that moment, which the 0.3.0 contract forbids. A
caller one buffer period late reads a bank BDMA has started refilling. Its
doc only asks callers to "call it promptly".

disco-analyzer (DAA ERRATA-023) passes the index `poll_ready` just returned,
so it is not affected today. The API simply does not enforce the rule.

### Root cause

`process_ready` trusts `idx`. The rule it should apply already exists for
`DcaDoubleBuf`: a `BankGuard` exposes only `inactive_bank(CT)` and re-checks
`CT` when released (INV-D15). `MicCapture` keeps raw-index banks instead of a
`DcaDoubleBuf` and did not apply that rule.

### Fix

`hwcore::dca` gains `bank_from_index` and `cpu_may_read_bank(idx,
current_target, engine_running)`, both crate-private and expressed through
the existing `inactive_bank`. While recording, `process_ready` returns 0 for
any bank except the inactive one. It re-checks `CT` after filtering and
returns 0 if BDMA switched onto the bank mid-read, which means the samples may
be torn (the `BankGuard` live re-check). A stopped engine still exposes both
banks. No signature changes.

This bounds what a caller can observe; it cannot stop BDMA from overrunning a
reader that is more than one period late. That stays a timing contract,
documented on `process_ready`. A token-based API (`poll_ready` returning a
non-copyable ready-bank handle), or moving `MicCapture` onto `DcaDoubleBuf`,
would make the wrong-bank case a compile error. That is a larger 0.3.0 API
change left for a separate decision.

### Verification

Host unit tests `running_engine_exposes_only_the_inactive_bank` and
`stopped_engine_exposes_both_banks_and_rejects_bad_indices` in
`platform/src/hwcore/dca.rs` cover the predicate. Neutralizing the check
(any valid index readable) turns both red; restoring it turns them green.

Bench round 2026-11-29 (DAA `cbdad7b` FreeRTOS CM7 + this change): BDMA
channel 1 runs in double-buffer mode into the claimed banks
(`CM0AR`/`CM1AR` = `0x3800_0800`/`0x3800_0C00`, `CT` toggling) and both banks
hold changing PDM data. The FreeRTOS CM7 consumer ticked neither source, so
round 1 did not exercise `process_ready`. That stall is outside `MicCapture`,
because line-in does not use it, and is filed as DAA ERRATA-024.

Bench round 2, 2026-11-29 (same source, DAA bare-metal CM7 build): **confirmed
on hardware.** The PDM tick counter (`0x3800_02A4`) advanced about 241/s, and
`PDM_RING.seq` advanced by the same amount. Every sampled published half held
non-zero filtered samples (for example, `0xBB46018C` ≈ −0.003). A rejected or
torn read would have published a zero-filled half. Resolving commit: `9ceb640`.

### Tracking

Found in the parent-repo review of the 0.3.0 handoff. Related: ERRATA-004,
ERRATA-006; DAA ERRATA-023 (downstream caller).

---

## How to add an entry

1. Assign the next monotonically increasing `ERRATA-NNN` id.
2. For a deviation from ratified specification, file a ⚪ entry and the
   affected phase's §15 amendment in the same change; cite the id in the
   execution commit subject.
3. For a stealth revert, the errata entry MUST land before the reverting
   change, as required by SBC-INV-7.
4. Add an Index row and, for ⚪ or 🔴, an `EOQ-NNN-ERRATA-NNN` row above.
5. Keep entries permanently. On resolution, record the resolving commit and
   verification evidence, change the status to 🟢, and remove its Open
   Questions row.
