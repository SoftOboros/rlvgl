<!-- ERRATA.md — Living Creator clock-source issue log activated from pinned SBC template. -->
# ERRATA — CREATOR

**Family:** CREATOR
**Phase docs:** `docs/bsp/CREATOR-*.md`
**Governed by:** [SBC-00](https://github.com/iraabbott/softoboros.com/blob/ddafeb3ffb20ab4ff924b925d88ca47577f2bafb/docs/spec-before-code/docs/SBC-00-CONCEPTS.md) SBC-INV-7 and SBC-INV-10; [Addendum B](https://github.com/iraabbott/softoboros.com/blob/ddafeb3ffb20ab4ff924b925d88ca47577f2bafb/docs/spec-before-code/docs/SBC-00-ADDENDUM-B.md). Activated 2026-10-11 from the pinned parent ERRATA template. No historical issue absence or broad family migration is inferred.

## Status legend

| Icon | Meaning |
| --- | --- |
| 🟢 | resolved — fix landed and verification recorded |
| 🟡 | diagnosed — root cause known and fix prescription clear |
| 🔴 | open — undiagnosed or unresolved |
| ⚪ | deviation-pending-ratification — awaiting §15 amendment |

## Open Questions

| EOQ id | Errata | Ask |
| --- | --- | --- |
| `EOQ-001-ERRATA-002` | `ERRATA-002` | Superseded 2026-11-14 by the diagnosis; neither original option fits (both the producer and the reader are wrong). See `EOQ-002-ERRATA-002`. |
| `EOQ-002-ERRATA-002` | `ERRATA-002` | Resolved 2026-11-14: fix approved and `rlvgl-chips-stm` 0.2.1 allocated (CRATES-CI-00 §15 0.1.40). |

The owner accepted source admission before code; no already disposed policy question is fabricated. Any new normative choice stops execution for owner review.

## Index

| Id | Title | Status | Phase | First seen |
| --- | --- | --- | --- | --- |
| `ERRATA-001` | Primary-only parser loses explicit virtual PLL source intent | 🟡 | CREATOR-00 §5 | 2026-10-11 |
| `ERRATA-002` | STM chip database pipeline writes a format the creator cannot read; published 0.2.0 ships it | 🟡 | CREATOR-00 §5 | 2026-11-14 |

## ERRATA-001 — Primary-only parser loses explicit virtual PLL source intent

**Status:** 🟡 diagnosed — owner recommendation accepted; implementation/verification pending
**First seen:** 2026-10-11
**Owning phase:** CREATOR-00, [concepts](CREATOR-00-CONCEPTS.md)

### Symptom

The unchanged H747 IOC declares virtual HSE source, while parser output lacks a PLL source and the generated PAC sequence falls through to HSI. Actual regenerated CM7 compilation separately fails in disabled logging macro syntax; missing nullable HSE renders literal `none` in diagnostics.

### Root cause

`bsp/ioc.rs` reads only `RCC.PLLSource`; the actual IOC has `RCC.PLLSourceVirtual`. The template selects HSI for its nullable string. Existing ownership admission did not resolve alternate key agreement. Logging/null-render syntax is a separate mechanical defect, not source admission authority.

### Fix

The owner accepted CREATOR-00 §5 source admission/agreement and unresolved diagnostics, preserving §6 unknown HSE. Implement in parser/generator/template; preserve unowned paths and existing optional logging boundary. Do not infer a hardware frequency or edit generated Rust directly. No resolving commit exists yet.

### Verification

Meaningful fixtures in already-admitted targets/unit modules, negative controls, genuine rebuilt Creator and unchanged single H747 IOC, retained generation delta and canonical CM7 diagnostic; no broad sweep or hardware claim. Results belong in execution receipts; this entry remains diagnosed until an actual resolving commit is recorded.

### Tracking

CREATOR-00 §15 revision 0.1.0 records accepted semantics before code. Old generation/compiler evidence and the root-owned release wave remain retained separately; no obsolete generation delta is restored.

## ERRATA-002 — Clock-admission test fails when ignored chipdb assets were regenerated

**Status:** 🟡 diagnosed — fix landed in the 0.3.0 line; corrected on crates.io when
`rlvgl-chips-stm` 0.2.1 is published
**First seen:** 2026-11-14
**Owning phase:** CREATOR-00, [concepts](CREATOR-00-CONCEPTS.md)
**EOQ:** `EOQ-001-ERRATA-002`

### Symptom

Pinned to `f5ae1bc`. In a checkout where the vendor database build
(`tools/build_vendor.sh`) and the STM32 board pipeline
(`scripts/stm32_afdb_pipeline.sh`) had already run,
`cli::bsp_gen::tests::actual_ioc_admission_follows_resolved_owner_and_pac_emission`
panicked at `src/bin/creator/bsp_gen.rs:871` with "numeric field did not have
utf-8 text ... when getting cksum for loader.bin.zst". It failed the same way
on stable 1.100.0 and nightly 1.102.0. After removing the ignored generated
files (`chipdb/rlvgl-chips-stm/assets/chipdb.bin.zst`, `db/`, `generated/`) it
passed on stable. Observed 2026-11-14 in a docker-vm container; local checks.

**Wider impact, found during diagnosis.** The published `rlvgl-chips-stm`
0.2.0 contains the same broken `assets/chipdb.bin.zst` (its decompressed data
starts `>loader.bin.zst` followed by zstd bytes), next to a good
`db/loader.bin.zst`. Its `build.rs` embeds the asset in preference to the
loader, so a creator built from crates.io gets a tar error on every STM MCU
pin-function lookup (`bsp_gen.rs` `load_mcu_af`), and `board_import.rs` reads
the same blob the same way. Checked 2026-11-14 by downloading the published
crate.

### Root cause

Diagnosed 2026-11-14 in a docker-vm container:

1. **Producer.** The committed `chipdb/rlvgl-chips-stm/db/loader.bin.zst` is
   the database the creator expects: a zstd-compressed **tar** with 2,272
   entries (`boards/`, `mcu/<MCU>.json`, `ip.json`). The pipeline
   `scripts/stm32_afdb_pipeline.sh` writes `mcu.json` into that same `db/`
   directory, then `tools/pack_chipdb.py` packs **every** file in `db/` into an
   older flat text format (`>name`, contents, `<`), including the binary
   `loader.bin.zst` as its first entry. Gate P staging and
   `scripts/publish_changed.sh` run this pipeline before packaging the crate,
   which is how 0.2.0 shipped it.
2. **Reader.** `load_mcu_af` (`src/bin/creator/bsp_gen.rs:383`) parses the
   decompressed data as tar first. On the flat blob the first header is
   `>loader.bin.zst` plus binary, so reading the checksum field fails ("numeric
   field did not have utf-8 text"); the `?` returns that error, and the
   flat-format fallback after the loop is never reached. In a fresh checkout
   there is no asset, so `build.rs` embeds the committed `db/loader.bin.zst`
   tar and the test passes. (Corrected 2026-11-14: an earlier version of this
   entry said a fresh checkout builds an empty database.)

### Fix

Proposed, awaiting `EOQ-002-ERRATA-002`:

- **Producer:** the pipeline writes the asset as a zstd tar in the
  `loader.bin.zst` layout (`mcu/<MCU>.json`, `boards/<board>.json`), built
  from its scrape output, and stops packing the `db/` directory. The flat
  packer stays only for the other vendor crates that use it.
- **Readers:** `load_mcu_af` and `board_import.rs` choose the parser by format
  (`board_import.rs` turned out not to be compiled: no module declares it, so
  only `bsp_gen.rs` changed)
  (`ustar` magic at offset 257 means tar, otherwise flat), so an unexpected
  format yields the right error or the fallback, not a misleading tar error.
- **Guard:** a `rlvgl-chips-stm` test that the embedded database is a tar
  containing `mcu/STM32H747XIHx.json`, run after the pipeline in Gate P, so
  this cannot ship again.
- **Release:** `rlvgl-chips-stm` 0.2.1 with the corrected asset (0.2.0 cannot
  be fixed in place); the creator's reader fix ships with `rlvgl` 0.3.0.

CI is unaffected today because each producing command runs in its own fresh
job on both lanes (CRATES-CI-00 §15 0.1.29); the publish path is affected.

### Verification

Running the vendor database build and the board pipeline and then this test in
one checkout passes on both lanes.

Implemented 2026-11-14 (CRATES-CI-00 §15 0.1.40). In a docker-vm container
checkout (local, stable 1.100.0): the new guard `tests/db_format.rs` fails on
the old flat asset ("not a tar archive"), which is the negative control. The
new pipeline writes a tar asset (1.3 MB: `ip.json`, 2,017 MCU files, 251
boards; the committed loader has 253 boards, the difference being boards the
pipeline skips or fails to convert) and its guard passes. The clock-admission
test that first exposed this passes with the regenerated asset. The new
format-detection unit test fails when detection is forced to "tar" (negative
control).

### Tracking

Found while measuring CRATES-CI-00 §15 0.1.29. Related to ERRATA-001 (same
clock-source admission path).

## How to add an entry

1. Assign the next monotonically increasing `ERRATA-NNN` id.
2. For a deviation, file the owning phase's §15 amendment in the same change and cite the errata in execution; for a stealth revert, record errata before the reverting change.
3. Add Index and stable EOQ rows for open/deviation states.
4. On resolution retain the entry, record resolving commit and actual verification, and update status. Never delete history.
