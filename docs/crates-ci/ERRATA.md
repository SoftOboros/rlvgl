# ERRATA — CRATES-CI

**Family:** CRATES-CI
**Phase docs:** `docs/crates-ci/`
**Governed by:** the current parent SBC-00 concepts and Addendum B, as adopted
in [CLAUDE.md](../../CLAUDE.md) and [the compatibility map](../spec-index/SBC-COMPATIBILITY.md).

## Status legend

| Icon | Meaning |
| --- | --- |
| 🟢 | resolved — fix landed and verification evidence recorded |
| 🟡 | diagnosed — root cause known and fix prescription clear |
| 🔴 | open — undiagnosed or unresolved |
| ⚪ | deviation-pending-ratification — awaiting a §15 amendment |

## Questions and dispositions

| EOQ id | Errata | Ask |
| --- | --- | --- |
| `EOQ-006-ERRATA-003` | `ERRATA-003` | Resolved by owner 2026-12-26: PCDN-55 accepted as drafted (CRATES-CI-00 §15 0.1.51, acceptance 0.1.52), together with the LPAR-09 amendment of 2026-12-24 ([LPAR ERRATA-001](../concepts/LPAR-ERRATA.md)). Removal of the `fatfs_nostd` feature, its adapter and the quarantine unit pending. |
| `EOQ-005-ERRATA-006` | `ERRATA-006` | Resolved by owner 2026-11-14: PCDN-48 option (a) (CRATES-CI-00 §15 0.1.37), declare at each package's next version; `rlvgl-playit` 0.2.5. |
| `EOQ-004-ERRATA-005` | `ERRATA-005` | Resolved by owner 2026-11-14: PCDN-47 accepted as recommended (CRATES-CI-00 §15 0.1.35). In-repo fix and floor lane pending; published 0.2.4 keeps 1.85 until a new `rlvgl-playit` version is allocated and published. |
| `EOQ-003-ERRATA-003` | `ERRATA-003` | Resolved by owner 2026-11-14: PCDN-45 accepted (CRATES-CI-00 §15 0.1.27); the fatfs build becomes a quarantine member under INV-C9. Workflow change and the `core_io` repair pending. |
| `EOQ-002-ERRATA-002` | `ERRATA-002` | Resolved by owner 2026-10-06: frozen tagged source, same-ref Gate P and manual-only continuation. Provider/full Gate P verification pending. |
| `EOQ-001-ERRATA-001` | `ERRATA-001` | Mechanism accepted 2026-10-10 in CRATES-CI-00 §15 0.1.4: bounded real source graph admission, extracted-only verification/consumers. Implementation/full proof pending. |

## Index

| Id | Title | Status | Phase | First seen |
| --- | --- | --- | --- | --- |
| `ERRATA-006` | Declaring the floor on already-published versions fails the Gate P drift check | 🟡 | CRATES-CI-00 §5 item 7, §15 0.1.35 | 2026-11-14 |
| `ERRATA-005` | `rlvgl-playit` declares Rust 1.85 but needs 1.88 | 🟡 | CRATES-CI-00 §5 item 7 (PCDN-45 (b)) | 2026-11-14 |
| `ERRATA-004` | `polish` CI job can never run | 🟡 | CRATES-CI-00 §5 (`ci.yml`) | 2026-11-14 |
| `ERRATA-003` | fatfs firmware CI job cannot fail; the build fails on every current compiler | 🟡 | CRATES-CI-00 §5 (`ci.yml`) | 2026-11-14 |
| `ERRATA-002` | Continuation can publish workflow-HEAD sources without same-ref Gate P | 🟡 | CRATES-CI-00 §5 | 2026-10-05 |
| `ERRATA-001` | Core/bridge deferral breaks unpublished core resolution | 🟡 | CRATES-CI-01b | 2026-10-05 |

## ERRATA-006 — Declaring the floor on already-published versions fails the Gate P drift check

**Status:** 🟡 diagnosed — fix landed in `ba3d57a` (PCDN-48 (a), CRATES-CI-00
§15 0.1.37); local online Gate P passes; hosted verification pending
**First seen:** 2026-11-14
**Owning phase:** CRATES-CI-00 §5 item 7 and §15 0.1.35; `scripts/crates_ci_stage.sh`
`check_published_drift`
**EOQ:** `EOQ-005-ERRATA-006`

### Symptom

With 0.1.35 implemented (`ef04958`), online Gate P staging in a container-local
snapshot (never pushed) refuses 22 packages: "already on crates.io with
DIFFERENT content (changed: Cargo.toml.orig)". They are every publishable
package still at a published version except the two asset-bearing crates,
which are exempt: `disco-assets` 0.2.2, `rlvgl-api` 0.2.2,
`rlvgl-audio-meters-core` 0.2.0, the seven non-STM `rlvgl-chips-*` crates,
`rlvgl-core` 0.2.8, `rlvgl-decomp` 0.2.3, the four `rlvgl-device-*` crates and
`rlvgl-kria-i2c` 0.2.5, `rlvgl-fs-sim` 0.2.4, `rlvgl-i18n` 0.2.2,
`rlvgl-micropython` 0.2.3 and `rlvgl-playit` 0.2.4. Before the edit, the
published `Cargo.toml.orig` of `rlvgl-core` 0.2.8 and `rlvgl-chips-ti` 0.2.1 is
byte-identical to the committed manifest; the only difference is the added
`rust-version` line.

### Root cause

`check_published_drift` ignores the normalized `Cargo.toml` but compares
`Cargo.toml.orig`, the original manifest Cargo packs into every crate. This is
correct: an edited manifest at a published version would never reach users.
§15 0.1.35's Consequences paragraph states the opposite ("the drift check
ignores `Cargo.toml`, so it does not require a bump for this field"); the
maintainer wrote it without checking `Cargo.toml.orig`. PCDN-47 (a) therefore
requires either new versions for those packages or a different rollout.

### Fix

Accepted 2026-11-14 (PCDN-48 (a), §15 0.1.37): declare the floor only in
packages getting a new version; list the rest in
`scripts/msrv_floor_pending.json` until their next version. The drift check is
unchanged. The held branch `pcdn-47-floor` is superseded.

### Verification

On resolution, online Gate P staging passes with the declared floor in place,
and the floor lane is green on the release ref. Local evidence for `ba3d57a`
(container-local snapshot, never pushed, 2026-11-14): online Gate P staging
stages all 31 packages with no drift refusal; the floor lane passes on 1.88.
Hosted CI has not run it.

### Tracking

CRATES-CI-00 §15 0.1.35 (ratified; its Consequences paragraph is wrong),
0.1.36 (PCDN-48) and 0.1.37 (acceptance). EOQ-005-ERRATA-006 resolved
2026-11-14. ERRATA-005 depends on this entry for its crates.io fix.

## ERRATA-005 — `rlvgl-playit` declares Rust 1.85 but needs 1.88

**Status:** 🟡 diagnosed — in-repo fix landed in `ba3d57a` (`rlvgl-playit` 0.2.5
declares 1.88; floor lane checks it); crates.io corrected on publication
**First seen:** 2026-11-14
**Owning phase:** CRATES-CI-00 §5 item 7; `playit/Cargo.toml`
**EOQ:** `EOQ-004-ERRATA-005`

### Symptom

Pinned to `4797128`. `playit/Cargo.toml` declares `rust-version = "1.85"`.
`cargo +1.87 check --locked -p rlvgl-playit` fails with E0658 ("`let`
expressions in this position are unstable") in its dependency `rlvgl-api`
(`api/src/protocol.rs:4452`); 1.88 passes. Observed 2026-11-14 in a Linux
container during the PCDN-45 (b) measurement (local checks, not hosted CI).
Published `rlvgl-playit` releases carry the same declaration, so Cargo's
version-aware resolver can select it for a 1.85 to 1.87 toolchain that then
fails to compile it.

### Root cause

The declaration was written when the crate built on 1.85; `rlvgl-api` later
adopted `let` chains (stable in 1.88). No gate builds any package on its
declared floor.

### Fix

Proposed in PCDN-47: declare 1.88 for every publishable package and add a
floor check. The minimal fix without PCDN-47 is `rust-version = "1.88"` in
`playit/Cargo.toml` plus its exact manifest receipt replacement.

### Verification

On resolution, `cargo +<declared> check --locked -p rlvgl-playit` passes, and
the floor check (if accepted) fails when the declaration is lowered below 1.88
as a negative control.

### Tracking

CRATES-CI-00 §15 0.1.27 (PCDN-45 (b)), 0.1.34 (measurement, PCDN-47) and 0.1.35
(acceptance). EOQ-004-ERRATA-005 resolved 2026-11-14.

## ERRATA-001 — Core and bridge deferral breaks unpublished core resolution

**Status:** 🟡 diagnosed — bounded mechanism accepted; implementation/full proof pending
**First seen:** 2026-10-05
**Owning phase:** CRATES-CI-01b, [draft isolation correction](CRATES-CI-01B-STAGING-ISOLATION.md)

### Symptom

The v0.2.7 candidate staging diagnostic packages core and the Ratatui bridge,
then cannot resolve platform's unpublished core minimum. The captured failure
first used `rlvgl-core ^0.2.6`. The October 5 online diagnostic subsequently
packages API 0.2.1, core 0.2.7 and bridge 0.1.1, then reproduces the failure on
platform's `^0.2.7` requirement. Restoring the extracted core patch previously
produced duplicate live/extracted API source identities.
[Diagnostic receipt](../releases/v0.2.7-validation.md).

### Root cause

Before the October 10 correction, [CRATES-CI-00 §6](CRATES-CI-00-CONCEPTS.md)
and `scripts/crates_ci_stage.sh::stage_crate` deferred extracted core and bridge
patches while later packages resolved in the live root workspace. That
exception conflicted with progressive resolution of unpublished dependencies.

### Fix

Accepted: use the effective CRATES-CI-00 §6 bounded graph-admission boundary,
preserving original manifests and Cargo-owned normalization. Extracted-only
verification, predecessor routing and consumers remain required. The owning
amendment precedes implementation; acceptance does not establish Gate P.

### Verification

The draft phase requires missing/staged predecessor negative and positive
controls, archive/manifest equivalence, clean-source refusal, metadata/drift
guards, nested lock restoration, complete staging and all three packaged
consumers. The root candidate's existing dirty-source refusal and five publisher
matrix checks are rerun independently; they do not close this defect. A
synthetic detached-package fixture packages a predecessor, fails without its
patch (exit 101), and succeeds with its extracted patch (exit 0). It proves
only that control, not real-crate inventory equivalence or the full Gate P.

### Tracking

[October 10 execution receipt](../releases/v0.2.7-staging-20261010.md): the
bounded helper has ten passing guard tests and actual API/core positive,
missing-API, dirty-source and absent-lock controls. The mixed full-set diagnostic
produced 18 archives then stopped at Ratatui's unsupported real ancestor
descriptor/inheritance. That new owning decision frontier and the remaining
full/consumer/CI gates stay open; this entry is not defect closure.

On 2026-10-06 the owner accepted decision 2's direction: original manifests,
Cargo-owned normalization and extracted-only dependencies, with lock equivalence
resolved before final ratification. CRATES-CI-00 §15 0.1.3 and CRATES-CI-01b
§15 0.1.1 record that acceptance and remaining condition. Effective §6 and the
governing stager remain unchanged; the full mechanism is not yet ratified.
On 2026-10-10 the owner accepted the exact bounded source admission exception.
CRATES-CI-00 §15 0.1.4 now amends effective §6. The historical Draft dispositions
above are preserved as history; 01B remains a Draft execution/verification plan.
Implementation identity, complete staging, consumer and CI proof remain open.
On 2026-10-10 the owner also accepted the enumerated real root and nested
Ratatui descriptor/member contexts. CRATES-CI-00 §15 0.1.5 amends effective
§6 before implementation; 01B §15 0.1.4 remains drafted. The
[new diagnostic receipt](../releases/v0.2.7-staging-descriptors-20261010.md)
separates the current completed-MPY snapshot from the earlier mixed archives,
records actual Cargo inventories and nested Git provenance, and retains clean
source, full consumer and Linux CI acceptance as distinct gates. Unexpected
workspace or additional source requirements remain an owning-decision stop.
On resolution record the implementation commit and actual verification proof.

## ERRATA-002 — Continuation source is not frozen to its selected release

**Status:** 🟡 diagnosed — owner disposition ratified; local implementation prepared, provider/full Gate P verification pending
**First seen:** 2026-10-05
**Owning phase:** CRATES-CI-00 §5, INV-C1 and INV-C6

### Symptom and root cause

The pre-correction `publish-continue.yml` records the latest tag but publishes from the workflow
checkout without a Gate P job dependency. A newer workflow revision can change
package sources after qualification of the selected release. Its explicit
workflow-revision policy and §5.4's naming of only `publish.yml` require owning
disposition; this record does not silently extend the effective contract.

### Accepted fix and verification

Freeze a tagged commit for both Gate P and publication, retain all three existing
consumers, and distinguish the preserved helper revision from package sources.
The [review packet](../releases/v0.2.7-continuation-wave3.md) contains an external
YAML/patch and a faithful local resolver reproduction. Proposed source controls
reject the later fixture HEAD (1) and accept the tagged commit (0); static YAML
and dependency-graph checks pass. No provider execution or actual publication
has been performed. Complete Gate P remains independently blocked by ERRATA-001.

### Tracking

EOQ-002-ERRATA-002 was resolved by the owner on 2026-10-06. CRATES-CI-00 §15
0.1.2 ratifies the frozen-source/same-ref gate correction and manual-only
continuation. The local workflow implements it; the primary Gate P checkout also
explicitly pins `github.sha`. See the [decision receipt](../releases/v0.2.7-continuation-decision.md).
This entry remains diagnosed pending committed implementation identity and
provider/full packaged-consumer evidence. ERRATA-001 still blocks staging.

## ERRATA-004 — `polish` CI job can never run

**Status:** 🟡 diagnosed — fix landed in `39eada9` (CRATES-CI-00 §15 0.1.29); hosted verification pending
**First seen:** 2026-11-14
**Owning phase:** CRATES-CI-00 §5; `.github/workflows/ci.yml` job `polish`

### Symptom

Pinned to `826b1c714cc3e7148462407d0cd957cb73a23277`. The `polish` job runs
`scripts/pre-commit.sh` under `if: github.event_name == 'push'`, but `ci.yml`
triggers only on `pull_request`, `schedule` and `workflow_dispatch`. The job is
skipped on every run; it showed as skipped on pull request 228.

### Root cause

The job condition and the workflow triggers disagree. No gate checks that a
job's condition is reachable.

### Fix

Remove the job (CRATES-CI-00 §15 0.1.29). The Gate P `precommit` shard already
runs `scripts/pre-commit.sh` on every pull request through `crates-ci.yml`.
The staged entry is removed from `scripts/ci_lanes.json`.

### Verification

On resolution, no job in `ci.yml` has an unreachable condition, and
`scripts/pre-commit.sh` runs on every qualifying path through exactly one job.

### Tracking

CRATES-CI-00 §15 0.1.28 (initial lane membership).

## ERRATA-003 — fatfs firmware CI job cannot fail

**Status:** 🟡 diagnosed — the feature, its adapter and the quarantine unit were
removed in `cbd6ca6` (PCDN-55, CRATES-CI-00 §15 0.1.52); hosted run not yet recorded
**First seen:** 2026-11-14
**Owning phase:** CRATES-CI-00 §5; `.github/workflows/ci.yml` job
`stm32h747i-disco-fatfs`
**EOQ:** `EOQ-003-ERRATA-003`, `EOQ-006-ERRATA-003`

### Symptom

Pinned to `826b1c714cc3e7148462407d0cd957cb73a23277`. The job is
`continue-on-error: true` and its build command ends with `|| true`, so it
reports success regardless of outcome; it did so on pull request 228. The
underlying build fails: with feature `fatfs_nostd`, the build script of
`core_io 0.1.20210325` panics with "Unknown compiler version, upgrade
core_io?" on stable 1.100.0 and on nightly 1.91 (2025-08-31), observed
2026-11-14 in a Linux container (local checks, not hosted CI). The same
target builds without `fatfs_nostd` on stable 1.100.0 and nightly 1.102.0.
Run as a quarantine unit through `scripts/ci_lanes.py` on the genuine
`nightly-2026-11-14` cohort, it fails the same way and the job exits 1.

### Root cause

`core_io`'s build script recognizes only compiler versions known at its last
release (2021) and panics otherwise. The job masks that failure twice, so no
gate has reported it.

### Fix

Proposed in [CRATES-CI-00 §15 0.1.26](CRATES-CI-00-CONCEPTS.md): make the job
a quarantine-set member under INV-C9, running with its real exit status and
citing this entry. Replacing or patching the `core_io` dependency of
`fatfs_nostd` is a separate source change and is not prescribed here.

### Verification

After the workflow change, the job shows red while this entry is open; as a
negative control it MUST stop reporting success when the build fails. On
resolution, the `fatfs_nostd` build passes on both cohorts and the unit leaves
the quarantine set.

### Tracking

PCDN-45, proposed in CRATES-CI-00 §15 0.1.26 and accepted in 0.1.27;
EOQ-003-ERRATA-003 resolved 2026-11-14. DISCO ERRATA-002 records the related gap in
target Clippy coverage for ARM-gated platform modules.

2026-12-24: the `core_io` repair this entry left open is taken up by CRATES-CI-00
§15 0.1.51 (PCDN-55, drafted, `EOQ-006-ERRATA-003`). It proposes removal, not
repair: `fatfs` 0.3.6 has no build without `std` except through `core_io`, the
adapter has no caller, and no CI run has ever compiled it. The entry stays 🟡
and the unit stays in the quarantine set until that is ratified and implemented.

2026-12-26: the owner accepted PCDN-55 ("Ratify"; CRATES-CI-00 §15 0.1.52).
`EOQ-006-ERRATA-003` resolved. The entry stays 🟡 until the removal lands and a
hosted run without a quarantine member is recorded.

2026-12-27: the removal landed in `cbd6ca6`. CRATES-CI-00 §15 0.1.53 lists the
receipt values and the checks run in the CI image; 0.1.54 (PCDN-56) admits one
more receipt value, for the DISCO example's README. No hosted run yet.

## Maintenance

Keep entries permanently. New deviations need their affected §15 record and
stable question handle. Resolve with the actual commit and verification
evidence; never delete the historical entry or silently change its authority.
