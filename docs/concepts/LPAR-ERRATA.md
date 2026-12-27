# ERRATA — LPAR

**Family:** LPAR
**Phase docs:** `docs/concepts/LPAR-*.md`
**Governed by:** the current parent
[SBC-00 concepts document](https://github.com/iraabbott/softoboros.com/blob/ddafeb3ffb20ab4ff924b925d88ca47577f2bafb/docs/spec-before-code/docs/SBC-00-CONCEPTS.md)
(SBC-INV-7 and SBC-INV-10) and Addendum B, as adopted in
[CLAUDE.md](../../CLAUDE.md) and the
[compatibility map](../spec-index/SBC-COMPATIBILITY.md).

Activated December 24, 2026 from the pinned SBC errata template. This dedicated
log governs the flat LPAR lane; `docs/concepts/ERRATA.md` remains MPY-only and
`docs/concepts/KI2C-ERRATA.md` remains KI2C-only. Activation records no inferred
historical issues beyond the entry below.

## Status legend

| Icon | Meaning |
| --- | --- |
| 🟢 | resolved — fix landed and verification evidence recorded |
| 🟡 | diagnosed — root cause known and fix prescription clear |
| 🔴 | open — undiagnosed or unresolved |
| ⚪ | deviation-pending-ratification — awaiting a §15 amendment |

---

## Open Questions

| EOQ id | Errata | Ask |
| --- | --- | --- |
| *(none)* | — | — |

`EOQ-001-ERRATA-001` asked whether the owner ratifies the LPAR-09 §15 amendment
drafted 2026-12-24. The owner answered "Ratify" on 2026-12-26; see ERRATA-001.

---

## Index

| Id | Title | Status | Phase | First seen |
| --- | --- | --- | --- | --- |
| `ERRATA-001` | LPAR-09 builds its FATFS source on an adapter that has never compiled | 🟡 | LPAR-09 §0, §5.A, §5.B, §5.E, §5.G, §10, §12 | 2026-12-24 |

---

## ERRATA-001 — LPAR-09 builds its FATFS source on an adapter that has never compiled

**Status:** 🟡 diagnosed — LPAR-09 §15 amendment ratified and applied
2026-12-26; adapter removed in `cbd6ca6`; hosted run not yet recorded
**First seen:** 2026-12-24
**Owning phase:** LPAR-09, [asset and filesystem sources](LPAR-09-ASSET-FILESYSTEM.md)
**EOQ:** `EOQ-001-ERRATA-001` (resolved 2026-12-26)

### Symptom

Pinned to `06357ce` on branch `v0.3.0`.

LPAR-09 treats the FATFS adapter in `rlvgl-platform` as working code that its
FATFS source consumes unchanged:

- §0 lists it among the call sites LPAR-09 "MUST NOT break"
  (`docs/concepts/LPAR-09-ASSET-FILESYSTEM.md:24`).
- §5.A says of `FatfsBlockStream`: "It is correct and working; LPAR-09 reuses
  it." (`:190-193`). §5.B's `Fatfs` row and §3's "FATFS source" row call the
  path `no_std + alloc` (`:230`, `:142`).
- §5.E builds `FatfsAssetSource` on `FatfsBlockStream` and
  `mount_and_list_assets` (`:434-444`), and §5.G lists `FatfsAssetSource` as
  `no_std + alloc` (`:517`).
- §10 records the adapter as "Consumed by `FatfsAssetSource` internally. Not
  modified." (`:603`).
- §12 requires that the existing `FatfsBlockStream` and `mount_and_list_assets`
  "are consumed, not forked" (`:655-657`, unchecked).

The adapter does not build, and no recorded build of it exists:

- It is compiled only with the `rlvgl-platform` feature `fatfs_nostd`
  (`platform/src/lib.rs:144-150`, `:253-258`), which enables `fatfs` 0.3 with
  `default-features = false` and the features `alloc` and `core_io`
  (`platform/Cargo.toml:57`, `:82`).
- Without its `std` feature, `fatfs` 0.3.6 requires the crate `core_io`
  (`extern crate core_io` in its `src/lib.rs`). The build script of
  `core_io 0.1.20210325`, its newest release (March 2021), panics with "Unknown
  compiler version" on every current compiler
  ([CRATES-CI ERRATA-003](../crates-ci/ERRATA.md)).
- The only CI job that builds the feature, `stm32h747i-disco-fatfs`, fails with
  `disco-firmware-fatfs exited 101` (hosted run 51581773433 on pull request #235,
  2026-12-24). The job masked its exit status from the commit that added it
  (`07240d0`, 2026-04-08) until the 0.3.0 line removed the masks, so no CI run has
  ever compiled the adapter.
- `platform/src/sd_fatfs_adapter.rs:16` imports `core_io::io` directly, and
  `rlvgl-platform` does not declare `core_io` as a dependency. By inspection the
  import would not resolve even if `core_io` built. This could not be tested,
  because the build stops in `core_io`'s build script first.

No code calls the adapter. `FatfsAssetSource` is not implemented
(`core/tests/lpar16_asset_cache.rs:14-16`), and the DISCO example reads FAT volumes
through `embedded-sdmmc` under the `sd_storage` feature
(`examples/stm32h747i-disco/src/device_storage.rs`).

### Root cause

LPAR-09 was drafted "from code evidence" (its §15, 2026-06-12): the adapter file
existed, and its presence was taken as proof that it worked. The one job that
would have shown otherwise reported success whatever happened.

`fatfs` 0.3.6 (January 2023) is the newest release on crates.io and has no way to
build without `std` except through `core_io`. So the FATFS source cannot be built
without `std` as LPAR-09 specifies it, on any released crate.

`core`'s own `fatfs` feature takes the crate with its default features, which
include `std` (`core/Cargo.toml:21`, `:48`), so §5.G's `no_std + alloc` row for
`FatfsAssetSource` was not backed by that feature either.

### Fix

Ratified by the owner on 2026-12-26 (`EOQ-001-ERRATA-001`):

1. LPAR-09 §15 amendment, drafted in the same change as this entry. It withdraws
   `platform/src/sd_fatfs_adapter.rs` as a building block. `FatfsAssetSource`
   stays in scope. The FAT implementation it uses without `std` is left open and
   needs a later §15 amendment before a `no_std` FATFS source is implemented.
2. CRATES-CI §15 0.1.51 (PCDN-55) was ratified with it (0.1.52): the adapter
   module and the `fatfs_nostd` feature are removed in `rlvgl-platform` 0.3.0,
   which is already a breaking release. CRATES-CI owns that change.

Item 1 is applied to LPAR-09 §0 to §14 in the ratification commit, `be90bf8`.
Item 2 is implemented in `cbd6ca6`.

### Verification

On resolution:

- No LPAR-09 section names `FatfsBlockStream`, `mount_and_list_assets` or
  `platform/src/sd_fatfs_adapter.rs` as existing code to consume.
- `rlvgl-platform` has no `fatfs_nostd` feature and no `core_io` in its dependency
  graph, and root `Cargo.lock` has no `core_io` package.
- The lane checker and hosted CI pass with no quarantine member.

Record the resolving commits and the hosted run before changing the status.

### Tracking

- LPAR-09 §15, entries of 2026-12-24 (drafted) and 2026-12-26 (ratified and
  applied).
- [CRATES-CI ERRATA-003](../crates-ci/ERRATA.md) and CRATES-CI-00 §15 0.1.51
  (PCDN-55, drafted), 0.1.52 (ratified) and 0.1.53 (implementation record).
- 2026-12-27: of the verification items above, the first two hold at
  `cbd6ca6` (root `Cargo.lock` has no `core_io`), and the lane checker passes
  with no quarantine member. The hosted run is still to be recorded.
- The affected acceptance items elsewhere stay as they are: LPAR-16 §6 and §14
  already record the FATFS fixture as open because `FatfsAssetSource` is
  unimplemented.

---

## How to add an entry

1. Assign the next monotonically increasing `ERRATA-NNN` id.
2. For a deviation from ratified specification, file the affected phase's §15
   amendment in the same change and cite the errata id in the execution commit.
3. For a stealth revert, land the errata before the reverting change.
4. Add an Index row and, for ⚪ or 🔴, a stable `EOQ-NNN-ERRATA-NNN` row.
5. Retain entries permanently; on resolution record the resolving commit and
   verification evidence, update status and remove its Open Questions row.
