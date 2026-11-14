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
| *(none)* | — | — |

---

## Index

| Id | Title | Status | Phase | First seen |
|---|---|---|---|---|
| `ERRATA-001` | Unsafe block hygiene rule is normative but not mechanically enforced | 🟡 diagnosed (owner chose Clippy lint, 2026-11-14) | Register-Mashing Discipline rule 7 (`CLAUDE.md`) | 2026-11-14 |
| `ERRATA-002` | ARM-gated platform modules receive no Clippy coverage; a deny-by-default lint is latent | 🟡 fix landed (`aac8c86`); hosted verification pending | Pre-Publish Validation Phase 1 (`CLAUDE.md`); `.github/workflows/ci.yml` | 2026-11-14 |
| `ERRATA-003` | Zephyr builds always send the second panel reset pulse | 🟡 diagnosed | DISCO Zephyr port; `platform/src/display_init.rs` | 2026-11-14 |

---

## ERRATA-001 — Unsafe block hygiene rule is normative but not mechanically enforced

**Status:** 🟡 diagnosed — owner disposition 2026-11-14: enforce with Clippy
**First seen:** 2026-11-14
**Owning phase:** Register-Mashing Discipline rule 7 (`CLAUDE.md`, "Unsafe
block hygiene"). No ratified DISCO phase document restates or owns the rule.
**EOQ:** `EOQ-001-ERRATA-001` — resolved 2026-11-14: the owner chose the Clippy
lint mechanism.

### Symptom

Pinned to `f5ae1bc1ef0c183ed9f3d8186a280ce18abb79a6` (`hotfix/v0.1.9`).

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

Pinned to `f5ae1bc1ef0c183ed9f3d8186a280ce18abb79a6` (`hotfix/v0.1.9`).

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
fails the unit; restoring passes. Resolving commit: `aac8c86`.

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

**Status:** 🟡 diagnosed — fix needs a CRATES-CI manifest admission and a Zephyr bench check
**First seen:** 2026-11-14
**Owning phase:** DISCO Zephyr port (`docs/disco-zephyr-guide/`); `platform/src/display_init.rs`

### Symptom

Pinned to `aac8c86`. `init_full_adapted_cmd` in `platform/src/display_init.rs`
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
compiles the check. Before `aac8c86` rustc reported it only as the
`unexpected_cfgs` warning on the board target, which no gate linted (ERRATA-002).
`aac8c86` keeps the behavior and allows that lint on the function, citing this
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

### Tracking

Found while fixing ERRATA-002 (`aac8c86`). Related: the FT5336 note in
`display_init.rs` and the Zephyr port guide.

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
