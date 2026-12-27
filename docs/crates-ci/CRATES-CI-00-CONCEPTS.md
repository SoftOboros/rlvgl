<!--
docs/crates-ci/CRATES-CI-00-CONCEPTS.md — Crates-Built Headed-Surface CI.
Initiative concepts doc per the Spec-Before-Code Planning Discipline
(CLAUDE.md). Commit-subject prefix: CRATES-CI-NN[a-z]:.
Status: RATIFIED 2026-06-10. See §15.
-->

# CRATES-CI-00 — Concepts: CI for Crates-Built Headed Surfaces

## §0 Authority policy

| Vocabulary domain | Authoritative source |
|---|---|
| Cargo packaging, registries, source replacement, `[workspace]` detachment | The Cargo Book (`cargo package`, `cargo vendor`, source-replacement chapters) |
| egui/eframe application model, accesskit tree, kittest harness | egui 0.33 / eframe 0.33 / `egui_kittest` 0.33 upstream docs |
| Playit wire protocol verbs and framing | `playit/README.md` + `playit/` crate source — owned by the playit crate, NOT restated here |
| Publishable crate set and topological order | `scripts/publish_changed.sh` (`ordered_crates`, printable via `--print-order`) locked by `tests/publish_changed_matrix.rs` |
| Downstream consumer recipe (custom simulator) | `docs/CUSTOM-SIMULATOR.md` |
| Existing test-tier registry | `docs/TEST-STRATEGY.md` |

Where this doc and an authority conflict, the authority wins and this doc
gains a §15 amendment.

## §1 Purpose

Close the CI gap that produced the v0.2.1/v0.2.2 release-repair divergence:
no CI job consumes rlvgl **as packaged crates** (the contractee distribution
story), and no CI job exercises either **headed surface** — the
`creator_ui` GUI wrapper or the windowed/wgpu simulator path. This
initiative defines the harnesses and gates so that both surfaces are
tested *as a downstream user would build them from crates.io*, headlessly,
before a release tag exists.

## §2 Problem statement

Branch `v0.2.2` (untagged; last published tag `v0.2.0`) is composed
entirely of release-repair commits — failures discoverable only at
publish/consume time:

| Commit | Repair | Failure class |
|---|---|---|
| `58bb737` | disco-assets metadata (name/version/license) | **P-META** packaging metadata |
| `bc69338` | publish-order dev-dependencies reshuffle | **P-ORDER** publish topology |
| `4d9255a` | 91-file v0.2.1 sweep; include-set tightening (`5e38de4`); publish order (`8dc2876`) | **P-META / P-ORDER / P-INCLUDE** |
| `9bee2f9` | fontdue reorder in `core/Cargo.toml` for feature resolution | **P-RESOLVE** feature resolution outside workspace |
| `0f038c7`, `28bcb91`, `dbce7fa`… | publish-continue workflow repairs | **P-ORDER** |

Why CI missed all of them:

1. `ci.yml` builds the **workspace in-tree** — path dependencies, unified
   feature resolution, no `include` enforcement. None of P-META, P-INCLUDE,
   P-RESOLVE, P-ORDER can manifest.
2. No workflow builds the `creator_ui` feature at all (`OPTIONS.md` calls it
   "heaviest feature; best off for CI"), so the eframe-0.33 GUI wrapper
   (`src/bin/creator_ui/`) bitrots silently — failure class **H-GUI**.
3. No workflow runs the windowed simulator path
   (`platform/src/simulator.rs`, winit + wgpu 0.19 + eframe 0.27/glow).
   Headless/`--automation-headless` paths are exercised (Phase 4.5);
   the headed path is not — failure class **H-SIM**.
4. The recursive-sim problem: the deliverable *is* a simulator, so "run the
   sim" is not a usable oracle; the oracle must be offscreen rendering +
   wire-protocol introspection, not a window.

## §3 Glossary

- **Headed Surface** — a build artifact whose primary mode opens a window:
  the GUI Wrapper and the windowed simulator. Testing a Headed Surface
  headlessly means driving its application logic and render output without
  a display server.
- **GUI Wrapper** — the desktop UI of `rlvgl-creator`: module
  `src/bin/creator_ui/` behind the root-crate `creator_ui` feature, entered
  by `rlvgl-creator` with no CLI args (`src/bin/rlvgl_creator/main.rs`).
  As defined in code; used without modification.
- **User Sim** — a downstream-authored simulator binary built **only from
  registry crates**, following `docs/CUSTOM-SIMULATOR.md`
  (`WgpuDisplay::new(w,h).run(...)`). Owned by this initiative as a
  canonical Consumer Project; does not exist in repo yet.
- **Consumer Project** — a throwaway, workspace-detached (empty
  `[workspace]` stanza) cargo project that depends on rlvgl crates by
  **registry source only** — no `path =`, no `[patch]` back into the
  workspace. Same detachment precedent as the CHIPS-\*-06 example crates.
- **Staged Registry** — a cargo source built from the output of
  `cargo package` across the publish list, substituted for crates.io via
  source replacement, so Consumer Projects build against the *packaged*
  artifacts before any tag exists.
- **Gate P (pre-publish)** — CI gate: all Consumer Projects build and pass
  their tests against the Staged Registry. Blocks tagging/publishing.
- **Gate R (post-publish / registry-truth)** — the same Consumer Projects
  built against real crates.io, run after publish and on a schedule.
- **Playit Wire Protocol** — the newline-delimited command protocol
  (`T`, `PD/PM/PU`, `KD/KU`, `QB/QE/QC`, `T@tag`, `D`, `?`, …). As defined
  in `playit/README.md`; used without modification at the verb level.
  Adapted: a new **transport/executor** binds the verbs to a kittest
  harness instead of an rlvgl widget tree (§7).
- **Kittest Engine** — an `egui_kittest` 0.33 `Harness` hosting
  `CreatorApp` in-process: drives `update()`, queries the accesskit tree,
  injects pointer/key events, renders snapshots without a window.
- **Snapshot Oracle** — deterministic offscreen render compared against a
  committed golden PNG with an explicit per-test threshold (never
  bit-exact across GPU/driver variation).

## §4 Source-of-truth map

| Concept | Owner |
|---|---|
| Wire protocol verbs/framing | `playit/` crate (`playit/README.md`) |
| Node automation client | `playit/node/src/index.js` (`launchDiscoSim` pattern) |
| Headless offscreen render | `platform/src/simulator.rs` (`WgpuDisplay::headless`, `headless_with_color_format`) |
| GUI Wrapper app state & update loop | `src/bin/creator_ui/app.rs` (`CreatorApp`) |
| Publish list & order | `scripts/publish_changed.sh` + `tests/publish_changed_matrix.rs` |
| Consumer recipe | `docs/CUSTOM-SIMULATOR.md` |
| Throwaway-project materialization pattern | `tests/bsp_esp32c3_compile.rs` family (compile-verify) |
| Playit-over-kittest executor | **owned by CRATES-CI-03/04** (this initiative); repo mirrors once landed |

One owner per concept; Consumer Projects cite these, never restate them.

## §5 Frozen decision — gate topology (Standards Action)

1. Two gates, **both** required for a conforming release: Gate P blocks the
   tag; Gate R verifies registry truth after publish and on
   the established daily verification schedule. Publishing has no timed trigger.
2. Gate P consumes the full ordered publish list (`ordered_crates` in
   `scripts/publish_changed.sh`; 26 crates as of the 2026-07-12 SCTD-04
   amendment) — packaging
   every crate is part of the gate even when a Consumer Project only
   depends on a subset, because P-META/P-INCLUDE failures are per-crate.
   The current list contains all 31 existing publishable crates. It includes
   the RLVGL-owned `ratatui-rlvgl` root workspace member at
   `crates/ratatui-rlvgl`. Gate P packages it immediately after `rlvgl-core`,
   its sole RLVGL dependency. The official Ratatui 0.30.2 source remains
   unmodified; its native workspace supplies only the finite preparation
   context described in §6 and §15 0.1.7.
3. Consumer Projects MUST NOT use `path` dependencies or `[patch]` entries
   pointing into the workspace. Violation = nonconforming run.
4. Both publishing workflows (`publish.yml` and `publish-continue.yml`) MUST
   require Gate P green on the exact frozen release commit before the publisher
   executes. Continuation is manual-only: resolve the latest release tag and
   previous tag to immutable commit SHAs, then use the same release SHA for
   packaging/consumers and publication. Publication MUST depend on successful
   Gate P, verify exact HEAD and a clean source checkout before authentication,
   and retain all three existing packaged consumers. A newer maintenance helper
   MAY be preserved from the workflow revision only when its identity is recorded
   separately and it executes against the frozen release sources. Changes to crate
   sources require a newly qualified candidate. The continuation workflow MUST
   NOT have a scheduled publishing trigger; registry throttling requires explicit
   operator retry after the reported reset time. Gate R's daily registry-truth
   verification remains independent of publication.
5. Crates.io publication MUST authenticate through Trusted Publishing, not a
   repository-stored long-lived registry token. Every publishing job MUST use
   the GitHub `release` Environment, grant only `contents: read` and
   `id-token: write`, exchange its OIDC identity through
   `rust-lang/crates-io-auth-action`, and pass that step's short-lived token to
   Cargo. Each owned crate MUST trust both `publish.yml` and
   `publish-continue.yml`, because either workflow can execute the same
   dependency-ordered publisher. A brand-new crate MUST receive its first
   publish manually before these configurations can be created; after that
   bootstrap it MUST join both Trusted Publisher configurations before the
   automated chain resumes.

6. Owner-accepted PCDN-15 supersedes the permanent dated qualification hold
   in 0.1.13 and the pending-policy clause in 0.1.14. Main SHALL build daily
   against the newest official nightly to detect drift. Every release SHALL
   pass all existing source/pre-publish and exact-ref Gate P guards against
   the most recent nightly. Resolve the official latest channel manifest once
   into an immutable dated cohort per workflow, and record its full-body hash,
   date and actual compiler/Cargo/component/target identities. Require all
   existing components and targets; missing inputs fail rather than silently
   falling back to an older nightly. Reconfirm newest identity at release
   preflight; an advanced cohort invalidates compiler qualification and requires
   requalification. Daily registry verification is separate from daily main
   compilation. Keep actual failures visible and every strict guard intact;
   no scheduled publication is admitted. See §15 amendment 0.1.15.

7. Owner-accepted PCDN-45 adds compiler lanes beside item 6, which is
   unchanged. A *build unit* is one package × target × feature set ×
   compiler-invoking command. Each unit CI runs belongs to exactly one set,
   except a vendor-toolchain job as defined below:

   - **Intersection set** — MUST pass on both the current-stable cohort and the
     newest-nightly cohort.
   - **Nightly-only set** — MUST pass on the newest-nightly cohort. Each member
     MUST name the nightly feature it uses.
   - **Quarantine set** — known failing on both lanes. Each member MUST cite an
     open errata entry, MUST run with its real exit status visible, and is
     excluded from the release decision only while that entry is open.

   Membership is recorded once, in `scripts/ci_lanes.json`, and checked by
   `scripts/test_ci_lanes.py`; workflows execute units through
   `scripts/ci_lanes.py` and MUST NOT restate membership. `scripts/pre-commit.sh`
   and `scripts/gate_p_supplements.sh` are entry points that run their units
   through the same runner. Moving a unit from the
   intersection set to the nightly-only set requires a §15 amendment naming the
   nightly feature (Specification Required). Moving a unit into the
   intersection set is Expert Review. Adding a quarantine member requires its
   errata entry first.

   A **vendor-toolchain job** builds a target that only a vendor's compiler fork
   supports, so neither dated cohort nor the declared floor can run it. It belongs
   to no set and is not evidence for any lane. It MUST be recorded in
   `scripts/ci_lanes.json` under `vendor_toolchain` with its workflow, job, exact
   toolchain version and reason; MUST install exactly that version; MUST NOT run
   lane units or prepare a cohort; and is subject to INV-C9. It MUST pass on the
   exact release ref. Adding, removing or re-pinning one requires a §15 amendment
   (Specification Required).

   A job that invokes Cargo, directly or through a shell script a step calls, MUST
   run lane units or be recorded in `scripts/ci_lanes.json`: under
   `vendor_toolchain`, or under `not_build_units`. A `not_build_units` job
   packages or publishes and is not evidence for any lane; anything it compiles
   MUST also be a lane unit. Each `not_build_units` entry carries its reason.
   `scripts/ci_lanes.py check` MUST refuse any other job that invokes Cargo.
   *(Amended 2026-12-23, §15 0.1.48. As ratified in 0.1.47 this read:
   "`scripts/ci_lanes.py check` MUST refuse a job that invokes Cargo and neither
   runs lane units nor is recorded here." Corrected 2026-12-23, §15 0.1.49. In
   0.1.48 the `not_build_units` condition read: "when it invokes Cargo but compiles
   nothing that belongs to a lane".)*

   Resolve the current stable channel manifest once per workflow into an
   immutable dated cohort with the same provenance, fail-closed inputs and
   actual-identity verification as the nightly cohort in item 6.

   On pull requests the stable lane over the intersection set is required. The
   nightly lane runs on every pull request with its result visible; it is
   required for nightly-only units and advisory for intersection units. Required checks are a repository setting outside the
   source tree and are set by the owner. Every release MUST pass the
   intersection set on both cohorts and the nightly-only set on the
   newest-nightly cohort, on the exact release ref, in addition to item 6. The
   daily main build runs both lanes.

   Builder environments install the dated cohorts resolved by the workflow
   rather than relying on a toolchain baked into the image. See §15 amendments
   0.1.26 and 0.1.27.

   The **declared floor** is the one `rust-version` that publishable packages
   declare. Every publishable package MUST build on it, and MUST declare it in
   the commit that next gives the package a new version; until then the
   package is listed with its already-published version in
   `scripts/msrv_floor_pending.json`. All declarations MUST name the same
   release. A third lane, the **floor lane**, installs exactly that release and
   MUST build every publishable package on it with the committed lockfile; its
   units form the floor set in `scripts/ci_lanes.json` and run on no other
   lane. The floor lane is required on pull requests and at release. A change
   that needs a newer compiler or standard-library API than the declared floor
   MUST raise the floor through this section first. See §15 amendments 0.1.34,
   0.1.35 and 0.1.37. A version published before its package declared the floor is
   recorded in `scripts/msrv_floor_pending.json` at that published version,
   whichever branch published it.

## §6 Frozen decision — Staged Registry mechanism (Specification Required)

*(Amended 2026-06-10 during CRATES-CI-01 validation, per the original
§6.4 escape hatch. The initially drafted pure directory-source
replacement is unimplementable for Gate P: a replaced crates.io source
must satisfy ALL dependencies, and the not-yet-published rlvgl versions
cannot be resolved through it, while third-party deps would all need
vendoring. `[patch.crates-io]` injects candidates that do not exist
upstream — the standard pre-publish mechanism.)*

1. Gate P packages in publish order (`scripts/crates_ci_stage.sh`), using
   workspace-detached temporary inputs that preserve each original manifest
   and every actual Cargo-selected payload byte. Cargo owns inventory,
   normalization and archive generation. Each archive is immediately extracted
   to `$STAGE_DIR/staged/<name>-<version>/` and its entry is appended to the
   progressive `$STAGE_DIR/patch-config.toml` BEFORE the next package runs.
   Every previously packaged dependency, including core and the owned
   Ratatui bridge, MUST resolve through its extracted package; no deferral,
   source fallback, fabricated manifest, dependency-minimum change, or manual
   archive/lock editing is permitted. Missing extracted predecessors fail.

   Cargo MAY load a separately recorded source graph-admission input for genuine
   path-only dev dependencies removed by Cargo normalization and their necessary
   real path closure. Every admitted file MUST come from its actual package's
   Cargo source inventory at the same frozen candidate, including original
   manifests and actual targets. Missing inventory files fail. An actual graph
   back-edge MAY point to the current package's input; previously packaged
   predecessors MUST still route to extracted archives. This permission only
   admits Cargo's pre-normalization graph; it does not admit source paths into
   normalized package verification or final consumers.

   Solely for Cargo archive preparation, the real RLVGL `Cargo.toml` workspace
   and nested `vendor/ratatui/Cargo.toml` workspace MAY additionally supply their
   actual ancestor descriptors and finite member context. Before execution,
   enumerate and fingerprint their original descriptor/member manifests,
   Cargo-selected payload inventories, actual targets and any inherited real
   shared readme/license paths. Preserve those bytes; Cargo owns interpretation
   of inherited values, inventory, normalization and generated members. The
   current bounded context is the root's 48 metadata members and Ratatui's 42
   metadata members, recorded by exact manifest path in
   `scripts/crates_ci_workspace_contexts.json`, superseding the previous
   47/43 inventories under the accepted migration in §15 0.1.7. Only the
   already-enumerated platform manifest fingerprint additionally changes for
   its accepted version allocation under §15 0.1.8. Under §15
   0.1.6, the root
   `rlvgl` member additionally admits only the integration-test target
   `tests/bsp_clock_ownership.rs`, fingerprinted by SHA256
   `02e67e0539fa9f86d41d2d4f349deca56c6bc0a1513950c9759a24a0925d153e`.
   Other workspace descriptors, new members/targets or additional source
   requirements MUST stop for an owning decision rather than recursively
   broadening admission. Previously
   packaged predecessors MUST still resolve through their extracted archives.
   Keep actual nested Git identity and dirty-overlay provenance; the outer
   repository identity MUST NOT replace nested Ratatui provenance. Checkout
   lock preservation includes retaining absence when no source lock exists.
   All additional admission inputs MUST become unavailable before normalized
   package verification and final consumers.

   Solely when preparing the owned `ratatui-rlvgl` package at
   `crates/ratatui-rlvgl/Cargo.toml`, its existing normal dependency
   `ratatui-core` with exact requirement `=0.1.2`, `default-features = false`
   and resolved original manifest `vendor/ratatui/ratatui-core/Cargo.toml`
   MAY activate and record the already-admitted finite native workspace context
   before adding that graph prerequisite. This permission applies only to that
   exact edge under §15 0.1.14; it adds no descriptor, member, target, source,
   policy fingerprint or publish-list entry. Preserve all existing descriptor,
   member, target and shared-file fingerprints, original Cargo inventories,
   actual nested Git provenance and checkout locks or their absence. Native
   admission inputs MUST become unavailable before normalized verification and
   consumers. Cargo-generated normalized metadata MUST resolve native
   `ratatui-core =0.1.2` from the registry, with no native path or additional
   native patch. Extracted owned predecessors remain mandatory. Every other
   unadmitted normal path edge MUST still fail; no generic activation or
   automatic context widening is granted.

   The extracted package's resolved metadata MUST contain local paths only for
   itself and its extracted staged predecessors; other packages MUST have registry
   sources. Any source admission/original-checkout route in that graph fails.
   Verification MUST still resolve after admission inputs become unavailable.
   Preserve and compare the source inventory and original manifest, record
   Cargo's normalized manifest, packaged lock and VCS provenance, and retain
   complete generated-member accounting separately from payload equality.
   Temporary input-graph locks may be changed only by Cargo. Checkout locks,
   including nested locks, MUST remain unchanged on success and failure.

   The owned `ratatui-rlvgl` is discovered exactly once by root workspace
   metadata and packaged at its dependency-ordered position against extracted core. Both
   extracted entries remain available throughout later packaging. The completed
   patch table points only into extracted archives and is consumed by all
   existing Consumer Projects. An unpublished predecessor/topology error remains
   a P-ORDER/P-RESOLVE failure; a subset diagnostic is not full Gate P.
   After installing the completed patch table, every Gate P Consumer Project
   MUST discard any `Cargo.lock` embedded by `cargo package` and resolve a fresh
   lock before building. Otherwise Cargo can retain an older registry version
   that still satisfies a caret requirement and mark the newer staged patch
   unused. Gate R retains registry-native lock behavior because it has no staged
   patch table.
2. The extracted package directories are NOT the workspace: they contain
   the normalized Cargo.toml and the packaged file set, so P-INCLUDE,
   P-META, and P-RESOLVE failures manifest exactly as they would for a
   crates.io download. INV-C2 forbids workspace paths, not staged
   package paths.
3. Known residual: patching does not exercise index/yank semantics or
   crates.io's server-side validation — that is Gate R's job; the split
   is intentional.
4. Asset-bearing crates mirror publish-time prep inside the staging
   script (`stm32_afdb_pipeline.sh` + force-add for rlvgl-chips-stm,
   `gen_ioc_bsps.sh` for rlvgl-bsps-stm), so the staged package contents
   match what `cargo publish` would upload.

## §7 Frozen decision — GUI Wrapper harness: playit over kittest (Standards Action)

1. The Kittest Engine is the **only** in-CI executor for the GUI Wrapper.
   No xvfb, no display server, on any CI job (INV-C5).
2. Two access layers share the one engine:
   - **Layer K (kittest-native)**: Rust `#[test]`s constructing `CreatorApp`
     directly — widget queries by accesskit label, wizard flows, snapshot
     tests. Lives with the root crate behind `creator_ui` (+ a
     test-only harness feature).
   - **Layer W (wire)**: `rlvgl-creator --automation-headless
     --playit-port=<n>` starts a TCP playit server; each verb executes
     against the Kittest Engine. Prints `PLAYIT_READY tcp://127.0.0.1:<port>`
     on stdout exactly like `rlvgl-disco-sim`, so `playit/node`'s client
     drives the GUI Wrapper unmodified.
3. Verb mapping (verb set frozen; mapping Specification Required):
   `QB:/QE:` → accesskit node lookup by label → bounds/existence;
   `T`/`PD/PM/PU` → kittest pointer injection; `KD:/KU:` → key injection;
   `D…` → snapshot pixel region dump in the existing hex framing;
   `?` → update-loop tick/frame counters. Verbs with no egui analogue
   (e.g. `C` star-crawl) return `ERR:unsupported` rather than being
   repurposed.
4. Widget addressing: playit tags ARE the egui/accesskit labels. Stable
   IDs needed for testing are added as labels in `creator_ui` code, not
   via a parallel tag registry.
5. `CreatorApp::new(manifest, path)` is already constructible outside
   `eframe::run_native` (`src/bin/creator_ui/mod.rs:160`). Automation mode
   MUST bypass the rfd `MessageDialog`/`FileDialog` pre-flight
   (`mod.rs:100-150`) — a missing manifest in automation mode is a startup
   error, never a dialog. All other rfd call sites must be unreachable or
   stubbed under automation (validated in CRATES-CI-03).
6. The eframe version skew is acknowledged and tolerated: GUI Wrapper on
   eframe 0.33.3 (root `Cargo.toml:249`), platform simulator on eframe
   0.27 (`platform/Cargo.toml:24`). `egui_kittest` is pinned to the GUI
   Wrapper's egui (0.33). Unifying the versions is out of scope (§11).

## §8 Frozen decision — User Sim Consumer Project contract (Standards Action)

1. A canonical Consumer Project `consumers/user-sim/` (workspace-detached)
   implements `docs/CUSTOM-SIMULATOR.md` verbatim shape: own resolution,
   own widget tree, registry deps only.
2. It MUST expose the same two headless modes as `rlvgl-disco-sim`:
   `--headless=<path>` frame dump and `--automation-headless
   --playit-port=<n>` with `PLAYIT_READY` handshake — proving the playit
   automation surface is reachable **from published crates**, not only
   from in-tree examples.
3. Its test suite: (a) builds against Staged Registry (Gate P) or crates.io
   (Gate R); (b) runs a `playit/node` script exercising tap → state-change
   → `QB`/`D` verification; (c) renders one golden PNG via
   `WgpuDisplay::headless` compared under threshold.
4. A second, minimal Consumer Project `consumers/creator-cli/` installs/
   builds `rlvgl` with `creator` and `creator,creator_ui` feature sets from
   the registry source and runs one CLI scan→convert round-trip plus the
   Layer-W handshake — this is the "GUI wrapper as built from crates" gate.

## §9 Invariant set

- **INV-C1** — No release tag without Gate P green on the same ref.
- **INV-C2** — Consumer Projects contain zero `path`/`[patch]` routes into
  the workspace (scanner-enforced in the Gate P workflow).
- **INV-C3** — Playit verb set is frozen vocabulary (Standards Action per
  `playit/README.md` ownership); the kittest executor maps or rejects,
  never extends, verbs without a playit-crate amendment first.
- **INV-C4** — Snapshot comparisons always carry an explicit threshold;
  bit-exact assertions are forbidden (GPU/driver variance).
- **INV-C5** — No CI job for this initiative requires a display server or
  xvfb. Software rasterization (lavapipe/llvmpipe) is permitted.
- **INV-C6** — `cargo package` artifacts consumed by Gate P are built from
  the exact release ref, never from a dirty tree (CI enforces clean
  checkout).
- **INV-C7** — Layer W's stdout handshake string `PLAYIT_READY tcp://…` is
  byte-compatible with `playit/node/src/index.js` expectations.
- **INV-C8** — No intersection-set unit depends on a nightly-only feature; every
  nightly-only unit names the feature that requires nightly (§5 item 7).
- **INV-C9** — No qualifying CI step masks its exit status (`|| true`,
  `continue-on-error`, or equivalent). A known failure is a quarantine member
  with an errata citation, not a silent pass (§5 item 7).

## §10 Reconciliation vs adjacent repo primitives

| Adjacent primitive | Relationship |
|---|---|
| `playit` crate / `playit/node` | Reused as-is (client + verbs). New executor backend only; `launchDiscoSim` generalizes to `launch(binPath, opts)` or gains a sibling — decided in CRATES-CI-04 with a playit-crate-side note, since `playit/node` is owned there. |
| `rlvgl-disco-sim --automation-headless` | Pattern source for handshake + flags; untouched. Remains the in-tree (non-crates) automation gate (Phase 4.5). |
| compile-verify tests (`tests/bsp_*_compile.rs`) | Materialize-throwaway-project pattern reused for Gate P harness code; Gate P differs in substituting the registry source instead of pointing at generated source files. |
| `scripts/publish_changed.sh` | Stays the publish authority. Gate P imports its ordered list (single source — read or generated, not copied). |
| `creator-e2e.yml` | Unchanged; covers in-tree CLI. Gate P's `consumers/creator-cli/` is the crates-built complement, not a replacement. |
| `docs/TEST-STRATEGY.md` | Gains tier entries for Gate P / Gate R / Layer K / Layer W once CRATES-CI-01..04 land. |

## §11 Non-goals

- Porting the GUI Wrapper to rlvgl's own widget tree.
- Unifying the eframe 0.27 (platform) / 0.33 (creator_ui) version skew.
- Headed (real-window) testing on macOS/Windows runners.
- Pixel-perfect cross-driver golden images.
- Replacing or wrapping crates.io with a self-hosted registry server.
- Testing `cargo install rlvgl` end-user ergonomics beyond what the
  Consumer Projects compile (may become a later phase by amendment).

## §12 Acceptance checklist (per phase)

- **CRATES-CI-00** (this doc): ratified §15 entry; `CLAUDE.md`
  applicability list and commit-prefix table amended.
- **CRATES-CI-01 — Gate P harness**: workflow `crates-ci.yml` packages all
  publishable crates from a clean ref, materializes the Staged Registry, and builds
  `consumers/creator-cli/` (CLI feature set only at this phase). Red on
  any P-META/P-INCLUDE/P-RESOLVE regression replayed from `9bee2f9`'s
  fontdue case as a fixture test.
- **CRATES-CI-02 — User Sim consumer**: `consumers/user-sim/` builds from
  Staged Registry; node script passes tap→verify; golden PNG within
  threshold; `--automation-headless` handshake verified by `playit/node`
  client unmodified (INV-C7).
- **CRATES-CI-03 — Kittest Layer K**: `CreatorApp` constructible under
  harness; rfd pre-flight bypassed in automation mode; ≥1 wizard flow +
  ≥1 snapshot test green in CI without display server (INV-C5).
- **CRATES-CI-04 — Playit Layer W**: `--automation-headless --playit-port`
  on `rlvgl-creator`; verb mapping per §7.3; driven by `playit/node`
  client; added to `crates-ci.yml` via `consumers/creator-cli/` with
  `creator_ui` features.
- **CRATES-CI-05 — Gate R**: post-publish + scheduled workflow building
  the same consumers against real crates.io; failure pages the repo via
  workflow failure (no silent skip).
- **CRATES-CI-06 — Retrospective**: `docs/crates-ci/CRATES-CI-RETROSPECTIVE.md`
  per the retrospective discipline.

## §13 Files cited

- `src/bin/rlvgl_creator/main.rs` (mode dispatch)
- `src/bin/creator_ui/mod.rs` (`run()`, rfd pre-flight, `CreatorApp::new`)
- `src/bin/creator_ui/app.rs`
- `platform/src/simulator.rs` (`WgpuDisplay::{new,run,headless,headless_with_color_format}`)
- `platform/Cargo.toml:21-24,59` (simulator feature, eframe 0.27)
- `Cargo.toml:249,401-434` (eframe 0.33.3, `creator_ui` feature)
- `scripts/publish_changed.sh:160-195`; `tests/publish_changed_matrix.rs`
- `playit/README.md`; `playit/node/src/index.js`; `playit/node/test/disco-sim.test.js`
- `docs/CUSTOM-SIMULATOR.md`; `docs/TEST-STRATEGY.md`; `OPTIONS.md`
- `.github/workflows/{ci,creator-e2e,publish,publish-continue}.yml`
- Evidence commits: `58bb737`, `bc69338`, `4d9255a`, `9bee2f9`, `5e38de4`, `8dc2876`

## §14 Unblocks

- Tagging v0.2.2+ with pre-verified packaging (ends the
  tag→publish→break→fix-commit loop of §2).
- The contractee crates-first distribution story: a bare Linux box with
  only crates.io access provably builds the creator CLI, the GUI wrapper,
  and a user-authored simulator.
- Future GUI Wrapper feature work (`docs/creator/UI-DESIGN.md` checklist)
  gains a regression harness before, not after, the features land.

## §15 Change log

- **2026-06-10** — Initial draft (CRATES-CI-00). Gate topology (§5),
  Staged Registry mechanism (§6), playit-over-kittest harness (§7),
  Consumer Project contract (§8) frozen pending ratification. Decisions
  taken with owner input: both gates; playit-over-kittest + kittest-native
  layers; new `docs/crates-ci/` family. **Status: DRAFT — awaiting
  ratification.**
- **2026-06-10** — **RATIFIED** by owner. CLAUDE.md applicability list and
  commit-prefix table amended in the ratification commit. Execution begins
  with CRATES-CI-01.
- **2026-06-10** — §6 amended during CRATES-CI-01 validation (per §6.4):
  pure directory-source replacement is unimplementable pre-publish
  (unpublished versions unresolvable; all third-party deps would need
  vendoring); mechanism is progressive `cargo package` + extract +
  `[patch.crates-io]` via `--config`. Findings during bring-up:
  (a) `rlvgl-audio-meters-core` was `publish = true`, depended on by
  `rlvgl-widgets`, but absent from the publish order and the matrix
  test — added to both; matrix test gained a cargo-metadata-derived
  completeness check so the omission class cannot recur. (b)
  `platform/src/blit.rs` ELF `link_section` broke all Mach-O host
  builds of rlvgl-platform (H-SIM-adjacent, crates-first story);
  gated to `target_os = "none"`.
- **2026-06-10** — CRATES-CI-02 landed: `consumers/user-sim/` (custom
  simulator per `docs/CUSTOM-SIMULATOR.md` from packaged crates; playit
  TCP handshake verified byte-compatible with the unmodified
  `playit/node` client per INV-C7; in-binary golden-PNG check at
  threshold 3/255 per INV-C4; node tap→pixel-diff test). Finding
  (P-INCLUDE, the gate's purpose): `rlvgl --features simulator` was
  unbuildable from packaged crates — `rlvgl-app-disco-demo` referenced
  10 `.rle` icons OUTSIDE its crate root via `include_bytes!`, so no
  packaged build of the umbrella simulator feature (including the
  published 0.2.1) could ever compile. Fixed as CRATES-CI-02a: icons
  vendored into `examples/apps/disco-demo/assets/`, umbrella
  `--features simulator` build added to the creator-cli smoke. Known
  residual: `disco-assets`'s `embed` feature has the same
  out-of-crate-root pattern (`$CARGO_MANIFEST_DIR/../media/...`) —
  feature-gated, unused by the simulator path; needs its own repair
  before any consumer enables `disco-assets/embed` from the registry.
  Deviation from §8.1 recorded: user-sim consumes
  `rlvgl-core`/`rlvgl-widgets`/`rlvgl-platform(simulator,fontdue)`/`rlvgl-playit(std)`
  directly rather than the umbrella `rlvgl` crate (more user-realistic;
  the umbrella path is covered by creator-cli per CRATES-CI-02a; the
  root crate also does not re-export `rlvgl-playit`, and platform's
  `draw_text` is a stub without `fontdue`).
- **2026-06-10** — CRATES-CI-03 landed: Layer K via
  `egui_kittest 0.33.3` (dev-dep; `eframe`+`snapshot`+`wgpu` features,
  `Harness::build_eframe` drives the unmodified `eframe::App` impl —
  the §7.5 "update→ui refactor" proved unnecessary; only `pub(crate)`
  visibility changes in `src/bin/creator_ui/mod.rs`).
  `tests/creator_ui_kittest.rs` (gated `required-features =
  ["creator", "creator_ui"]`): boot/menu-tree assertions, Build→Fonts
  Pack wizard flow, and `creator_ui_boot` wgpu snapshot at explicit
  threshold 0.8 (INV-C4), all headless (INV-C5). §7.5's rfd pre-flight
  bypass confirmed already satisfied: `CreatorApp::new` is rfd-free;
  the dialogs live only in `run()`. Layer W (TCP playit server) remains
  CRATES-CI-04.
- **2026-06-10** — CRATES-CI-04 landed: Layer W. New root-crate feature
  `creator_ui_automation = ["creator_ui", "dep:egui_kittest",
  "dep:rlvgl-playit", "rlvgl-playit/std"]`; `rlvgl-creator
  --automation-headless --playit-port=<n>` (detected before CLI
  routing; missing manifest is a startup error per §7.5) hosts
  CreatorApp in a kittest harness and serves the playit verb set over
  loopback TCP with the `PLAYIT_READY` handshake (INV-C7).
  INV-C3 satisfied by construction: the wire codec is reused from
  `rlvgl_playit::protocol` (`parse_command`/`format_response`), the
  executor only maps or rejects — `QB:/QE:` → accesskit label lookup
  (§7.4 tags-are-labels), `T`/`T@`/`PD/PM/PU` → kittest pointer,
  `KD:/KU:` → egui keys, `?` → step counters, `D` → wgpu region dump
  in playit hex framing with documented `ERR: render-unavailable`
  degradation when no GPU adapter exists (CI containers; accesskit
  verbs unaffected), `MT`/`RS/RE/RD`/`C` → `ERR: unsupported`.
  creator-cli smoke now builds
  `creator,creator_ui,creator_ui_automation` from the staged package —
  the §12 "creator_ui from packaged crates" proof — and runs
  `consumers/creator-cli/test/creator-ui.test.js` through the
  unmodified `playit/node` client.
- **2026-06-10** — CRATES-CI-05 landed: Gate R.
  `.github/workflows/gate-r.yml` (workflow_run after "Publish" success
  + daily 16:30 UTC schedule offset from publish-continue + dispatch)
  runs `GATE=r` lib-smoke and user-sim plus
  `consumers/creator-cli/gate_r.sh` — the literal end-user path
  (`cargo install rlvgl --features creator` from crates.io, then the
  smoke round-trip). No `continue-on-error` anywhere (§12 no-silent-
  skip). KNOWN RED until v0.2.2 publishes: "0.2" resolves to the
  broken 0.2.1 simulator path (see CRATES-CI-02a entry); the red is
  the truthful registry state and turns green at the next publish.
- **2026-06-10** — CRATES-CI-01a: two Gate P blind spots closed after
  the first real publish attempt. (a) **P-META hard gate**:
  `cargo package` only WARNS on missing `description`/`license` but
  `cargo publish` hard-fails — disco-assets reached the publish step
  with no `license` field. The staging script now promotes that
  warning subset to errors. (b) **Version-drift gate**: a crate whose
  version already exists on crates.io with DIFFERENT content is
  silently skipped by the publish script's already-published check,
  shipping stale code. Staging now compares each packaged archive
  against the published one (member-content compare, ignoring
  `.cargo_vcs_info.json` / normalized `Cargo.toml` / `Cargo.lock`)
  and fails listing every drifted crate. First audit found real drift
  in `rlvgl-micropython` 0.2.0 (bumped to 0.2.2) and disco-assets
  0.2.0 (metadata fixed + bumped to 0.2.2). `CRATES_CI_OFFLINE=1`
  skips drift checks for airgapped iteration.
- **2026-06-10** — CRATES-CI-01a amendment: the two asset-bearing
  crates (`rlvgl-chips-stm`, `rlvgl-bsps-stm`) are PERMANENTLY exempt
  from the drift gate (loud log line, never silent): their packaged
  content embeds pipeline-regenerated artifacts that are not
  byte-reproducible run-to-run — verified by a full-prep repro where
  ONLY `assets/chipdb.bin.zst` differed on an otherwise untouched
  crate. The first CI execution of the drift gate (publish
  workflow_dispatch runs from main) failed on exactly this false
  positive; local validation had masked it because `SKIP_ASSET_PREP=1`
  skipped those crates' checks. Their source-change → publish
  discipline rides the path mappings in `publish_changed.sh`.
- **2026-06-10** — CRATES-CI-06: initiative retrospective drafted at
  completion (`CRATES-CI-RETROSPECTIVE.md`). Acceptance event: v0.2.2
  published through Gate P and verified green by Gate R against live
  crates.io the same day. The retrospective's §6 forward constraints
  (FC-1…FC-6) are normative for future initiatives. Initiative CLOSED;
  further work proceeds by §15 amendment + sub-letter phases.
- **2026-06-10** — Post-close amendment (owner request): pre-publish
  gauntlet (CLAUDE.md, the maintained phase list — no separate
  /pre-publish skill file exists) gains **Phase 6.5**: cheap
  `cargo check -p rlvgl-platform --features linux_fbdev` on
  `aarch64-unknown-linux-gnu` and `armv7-unknown-linux-gnueabihf`
  (BBB prong). Same defect class as the Mach-O `link_section` break
  (§15 CRATES-CI-01 entry, retrospective divergence 3): host/arch
  coverage gaps in published crates are invisible to x86-Linux-only
  CI. Prerequisite documented (`rustup target add …`; check-only, no
  cross-linker). Validated green on both targets before recording
  (FC-1). Note: requested feature spelling `linux_evdev` does not
  exist — `linux_fbdev` gates both the fbdev and evdev modules
  (`platform/src/lib.rs:76-79`).
- **2026-07-12** — SCTD-04 release amendment: Gate P and the publish chain
  now include the first `ratatui-rlvgl` release. CI initializes the Ratatui
  submodule; the excluded crate is versioned, packaged, staged, drift-checked,
  and published by manifest path immediately after `rlvgl-core`. The ordered
  release set is now 26 crates. The later PR to the Ratatui project is a
  separate upstream action and is not a prerequisite for publishing the
  bridge from the pinned SoftOboros contribution branch.
- **2026-07-12** — SCTD-04 Gate P validation amendment: packaging the bridge
  against staged `rlvgl-core` is retained at its dependency-ordered position,
  then both its and extracted `rlvgl-core`'s `[patch.crates-io]` consumer entries
  are deferred until the root package loop completes. This prevents the live
  submodule/core paths and their extracted counterparts from producing an
  ambiguous duplicate-core lockfile source. Consumer gates still receive both
  extracted entries. The submodule lockfile is backed up and restored around
  packaging.
- **2026-07-12** — Gate P host-target amendment: the creator-cli and user-sim
  harnesses locate debug binaries in either Cargo's default `target/debug`
  layout or `target/<rustc-host>/debug` when a repository/user Cargo config
  sets `build.target`. This makes local macOS release validation exercise the
  same staged consumers as Linux CI without changing CI's artifact path.
- **2026-07-12** — Gate P packaged-lock amendment: every Gate P consumer now
  discards its pre-patch lockfile before resolution. The creator consumer had
  retained registry `rlvgl-core 0.2.4` from the root package lock even after
  staged `rlvgl-core 0.2.5` was installed in `[patch.crates-io]`; Cargo therefore
  compiled the registry crate and correctly failed the provenance assertion.
- **2026-07-13** — Trusted Publishing amendment (owner direction): the 403 on
  `rlvgl-chips-silabs 0.2.1` showed that the repository token path was no
  longer an accepted release authority. §5 now requires GitHub OIDC exchange
  through `rust-lang/crates-io-auth-action`, the `release` Environment, and
  per-crate trust for both publisher workflow filenames. The first
  `ratatui-rlvgl` release remains a one-time manual bootstrap because crates.io
  cannot configure a Trusted Publisher before a crate exists. The same change
  quotes the workflow-supplied base revision so an empty/manual `*` value
  cannot expand to a repository filename.

### 0.1.0 — 2026-10-05 — drafted

**Author:** Codex
**Change kind:** semantic
**Touches:** §6, INV-C1, INV-C2, INV-C6
**Summary:** Records ERRATA-001 and proposes CRATES-CI-01b isolated packaging; §6 remains unchanged pending exact mechanism disposition.

#### Rationale

The core/bridge deferral hides an unpublished predecessor needed by later
packages, while restoring it in the live root produces duplicate source
identities. [The drafted correction](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/crates-ci/CRATES-CI-01B-STAGING-ISOLATION.md)
specifies archive/manifest equivalence, predecessor negative controls and
complete consumer proof. [ERRATA-001](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/crates-ci/ERRATA.md) remains pending ratification.
Considered and rejected: reducing dependency minima, live-source fallback,
or counting a partial run as Gate P. The effective mechanism, clean-source
rule, metadata/drift checks, release gate and owner decision remain unchanged.

### 0.1.1 — 2026-10-05 — drafted

**Author:** Codex
**Change kind:** semantic
**Touches:** §5, INV-C1, INV-C6
**Summary:** Records ERRATA-002 and proposes frozen-source, same-ref Gate P for continuation; effective workflow and §5 remain unchanged.

#### Rationale

The continuation resolves a release tag but executes its publisher against the
workflow revision without a Gate P dependency. The
[concrete review packet](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/releases/v0.2.7-continuation-wave3.md) separates helper
maintenance from package-source qualification and retains all consumers/OIDC
requirements. [ERRATA-002](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/crates-ci/ERRATA.md) awaits owning disposition. A static/local
fixture pass does not replace full Gate P or provider execution. Updating only
the helper while packaging unqualified later crate sources was rejected as a
solution to the owner's one-candidate requirement.

### 0.1.2 — 2026-10-06 — ratified

**Author:** Codex, recording owner direction
**Change kind:** semantic
**Touches:** §5, INV-C1, INV-C6
**Summary:** Owner accepts frozen-source same-ref Gate P for continuation and removes its timed publishing trigger.

#### Rationale

The owner agreed to decision 1 and directed that timed publishing runs are no
longer needed. This ratifies the source/gate correction proposed in 0.1.1,
adds manual-only continuation, and preserves separate helper identity. The
publisher has no local five-crate cutoff; this amendment does not assume removal
of registry-side rate limits. Existing HTTP 429 diagnostics and indexing waits
remain. Gate R's existing daily verification schedule remains independent, and its
post-publish trigger follows successful primary and continuation runs.
[The decision receipt](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/releases/v0.2.7-continuation-decision.md) records the
implementation and bounded checks. ERRATA-002's owner question is settled;
provider execution and full Gate P remain verification gates. ERRATA-001 and
its staging-mechanism decision are unchanged.

### 0.1.3 — 2026-10-06 — drafted

**Author:** Codex, recording owner direction
**Change kind:** semantic
**Touches:** §6, INV-C1, INV-C2, INV-C6
**Summary:** Owner accepts detached-packaging direction with original manifests and Cargo-owned normalization; exact lock mechanism awaits equivalence and final ratification.

#### Rationale

Decision 2 was accepted with its stated remaining lock-resolution condition.
[CRATES-CI-01b](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/crates-ci/CRATES-CI-01B-STAGING-ISOLATION.md) records those accepted
constraints. [The follow-up receipt](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/releases/v0.2.7-staging-decision.md)
records the bounded experiment. No dependency minimum, live-source fallback,
archive member or failed lock comparison is waived. Effective §6 remains
unchanged until the detailed mechanism is ready for final ratification.

### 0.1.4 — 2026-10-10 — amended

**Author:** Codex, recording I. Abbott's acceptance
**Change kind:** semantic
**Touches:** §6
**Summary:** Owner makes bounded real source graph admission effective before detached packaging; extracted-only verification, predecessor routing and all release gates remain required.

#### Rationale

The owner accepted recommendations 1–6 on 2026-10-10 and authorized parallel
implementation. This adopts the exact admission boundary proposed in
[the October 7 mechanism packet](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/releases/v0.2.7-staging-mechanism.md) for
[ERRATA-001](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/crates-ci/ERRATA.md). The historical core trial separated Cargo's loading of
real path-only dev dependencies from its normalized package graph; its all-member
comparison and missing extracted-API control are recorded in
[the historical receipt](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/releases/v0.2.7-packaging-wave4.md). Those transcript-
recovered observations are historical evidence, not fresh qualification of the
restored candidate or recovered raw archives.

Considered and rejected: suppressing extracted core/bridge entries, replacing
real dependency manifests, lowering version minima, removing a source lock to
make a trial succeed, and allowing consumer paths into the source admission
graph. Each hides the original resolution or distribution defect. Cargo retains
ownership of inventory, normalization, archive generation and external input-
graph lock updates. Original manifests and checkout locks remain preserved.
This changes §6's deferral mechanism, not INV-C1, INV-C2 or INV-C6, the release
set/order, selective versions, asset preparation, metadata/content-drift checks,
clean-source refusal, the three consumers, provider CI or publication authority.
Implementation is authorized against this ratified concepts amendment. The
[01B execution plan](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/crates-ci/CRATES-CI-01B-STAGING-ISOLATION.md) remains Draft with its
remaining acceptance gates open; this entry is not its ratification or Gate P.

### 0.1.5 — 2026-10-10 — amended

**Author:** Codex, recording I. Abbott's acceptance
**Change kind:** semantic
**Touches:** §6
**Summary:** Owner authorizes the enumerated real root and nested Ratatui descriptor/member contexts solely for Cargo archive preparation, preserving extracted predecessors and admission-free verification/consumers.

#### Rationale

The owner accepted both latest recommendations on October 10 local time after the bounded
execution stopped on Ratatui's inherited descriptor. The exact frontier and two
dispositions are recorded in [that receipt](https://github.com/SoftOboros/rlvgl/blob/a2b48e108ae9e0623d2bb6217cef73f0113e8708/docs/releases/v0.2.7-staging-20261010.md).
This amendment is recorded before governing implementation. Root and nested
Ratatui are the only additional workspace contexts authorized: their actual
descriptor bytes and finite actual member/target contexts must be enumerated
before preparation. Cargo, rather than fabricated ancestors or flattened
inheritance, interprets those inputs and generates normalized archives. Any
unexpected workspace or additional source requirement stops for a new owning
decision; this is not recursive workspace admission.

Considered and rejected: continuing the previous fail-closed diagnostic as if
full staging passed, omitting bridge/root from the publishable set, inventing an
ancestor, rewriting inherited values, bypassing a predecessor through original
source or registry, and assigning the outer AA Git identity to nested ED source.
The selected disposition preserves real manifests, payload inventories/targets,
actual nested Git provenance including dirty overlays, and every checkout lock's
bytes or absence. Source admission is solely for archive preparation, must become
unavailable before normalized verification and consumers, and does not waive
clean-source, asset, metadata/drift, full-set, three-consumer or Linux CI gates.
The 01B plan remains Draft. A frozen hashed uncommitted candidate permits local
diagnostics; it is not a clean release ref or authorization to create a source
commit before the remaining CLAUDE prepublish gates pass.

### 0.1.6 — 2026-10-11 — amended

**Author:** Codex, recording I. Abbott's acceptance
**Change kind:** semantic
**Touches:** §6
**Summary:** Owner admits only the already approved BSP clock-ownership regression target into the finite root archive-preparation context.

#### Rationale

The owner accepted the one-target staging recommendation on October 11 local
time after the unchanged workspace guard refused the new Cargo-discovered
integration test. This amendment is recorded before governing implementation.
Only `tests/bsp_clock_ownership.rs` in the root `rlvgl` member is additionally
admitted, with SHA256
`02e67e0539fa9f86d41d2d4f349deca56c6bc0a1513950c9759a24a0925d153e`.
It supplies the separately approved BSP null-owner regression coverage.
The actual root and nested Ratatui descriptor bytes, original manifest/shared
file fingerprints, and 47/43 member sets remain unchanged. Governing finite
context implementation SHALL enumerate only this additional target. Every
other unexpected descriptor, member, target or source requirement remains an
owning-decision stop.

Considered and rejected: removing or hiding the approved regression test,
automatically admitting future Cargo-discovered targets, or disabling the
unchanged fail-closed target guard. Those bypass the finite admission boundary.
Original Cargo inventories and normalization, progressive extracted
predecessors, withdrawal of admission inputs before normalized verification
and all consumers, genuine nested Git/overlay provenance, checkout lock bytes
or absence, clean release-ref, metadata/drift, normal asset preparation,
full ordered publish set, all three consumers and Linux same-ref/provider
gates remain required. Root/core allocation remains 0.2.7; this amendment does
not ratify the Draft 01B execution plan or establish Gate P/publication readiness.

### 0.1.7 — 2026-10-12 — amended

**Author:** Codex, recording I. Abbott's acceptance
**Change kind:** semantic
**Touches:** §5, §6
**Summary:** Records the accepted RLVGL-owned bridge migration and its exact
finite archive-preparation contexts; all release guards remain required.

#### Rationale

The owner accepted PCDN-07 and the migration plan, then authorized the owned
bridge/fonts, compatibility and Stage/publisher integration slices. This entry
records that accepted scope before adoption through protected PRs. It supersedes
the current nested-bridge discovery and 47/43 context allocation; earlier dated
entries retain their historical scope.

`ratatui-rlvgl` is the regular root workspace member at
`crates/ratatui-rlvgl/Cargo.toml`, discovered exactly once through root metadata.
Its archive includes the four existing packed font variants and their notices.
The official Ratatui 0.30.2 source is pinned, unmodified, to commit
`e665c36cb14752a61cd777fbd06dbef8474f2add`, tree
`cc2e7266ebf5e17f9250ef2d7bab1222dc62150f`. Its native core retains its genuine
nested workspace and Git provenance; that context does not add another bridge
or native crate to the RLVGL publish list.

Actual locked Cargo metadata enumerates exactly 48 root members and 42 native
members. `scripts/crates_ci_workspace_contexts.json` fingerprints their actual
descriptors, member manifests, targets and inherited shared files; its accepted
inventory SHA256 is
`c757a5affa3761214abbddcc1cf9aa14d01a10c9c1232808cf39585a5a9a9f1c`.
The root descriptor SHA256 is
`ddb1ee0b32907519e0bf804b158e2494090e1b14b634868b0efb4f63776a2c3e`;
the native descriptor SHA256 is
`a5007fe4cb0d9901302c5eb201941dcec82755370917144e312d2bfe9e5a6567`.
These are finite inventories for this candidate, not permission to discover
and admit future descriptors, members, targets or sources automatically.

The existing 31-crate order is unchanged, with core immediately before the
bridge. Selective candidate versions are bridge 0.1.2 and root 0.2.8; core
remains 0.2.7 and the other published packages retain their existing versions.
Released A2/v0.2.7 and original parent pins remain unchanged. The future release
identity requires separate admission.

Progressive extracted predecessors, absence of source fallback, withdrawal of
preparation inputs before normalized verification and consumers, actual nested
Git/dirty-overlay provenance, checkout lock bytes or absence, clean-source
refusal, metadata/content drift, normal asset preparation, the full ordered set,
all three existing consumers, full source validation and Linux same-ref/provider
gates remain required. Existing failed results remain open; this amendment does
not ratify Draft 01B, waive a guard, qualify Gate P or authorize publication.
The governing amendment follows the protected amendment-first PR route before
behavior adoption. Any unexpected requirement stops for an owning decision.

### 0.1.8 — 2026-10-12 — amended

**Author:** Codex, recording I. Abbott's acceptance of PCDN-08
**Change kind:** semantic
**Touches:** §6 finite context and selective-version boundary
**Summary:** Owner admits the existing platform member's version fingerprint
for the exact scanout diagnostic correction, without changing context membership.

#### Rationale

The owner accepted the named snapshot correction in SCTD-04 §15 0.1.1 and its
mandatory `rlvgl-platform` 0.2.6 to 0.2.7 allocation. The snapshot is shipped in
the immutable published 0.2.6 archive; changing it at that version would violate
P-DIFF. Only `platform/Cargo.toml`'s already-enumerated member fingerprint may
change in `scripts/crates_ci_workspace_contexts.json`, computed from the actual
candidate bytes and verified against locked Cargo metadata before execution.
Record and freeze the resulting policy identity. Root/native descriptor bytes,
48/42 member sets, targets and inherited shared files remain unchanged.
Prior dated fingerprints and failed results retain their historical scope.

The actual platform manifest SHA256 for this allocation is
`27ac01c83570036e437abd7f9b60eb74f1bba0358c568f06a634a4918ff07e61`.
The resulting finite-context policy SHA256 is
`460242ed77e45a8115dac0474f6a6e6d83170257843f23ccd5dbfbeb81aa8a1c`;
locked root/native metadata verifies the unchanged 48/42 inventories.

Cargo may regenerate only the necessary platform-version entries in the root
and IDF candidate locks before they are frozen for validation; no unrelated
dependency-resolution churn or manual lock editing is admitted. All other six
active locks, including official Ratatui's, remain exact. Bridge 0.1.2 and root
0.2.8 retain their accepted allocation; core stays 0.2.7 and other published
versions and dependency minima remain unchanged.

No additional descriptor/member/target, source fallback, diagnostic normalization,
fixture refresh or guard waiver is granted. The full 31-crate order, extracted
predecessors, unavailable preparation inputs before verification/consumers,
actual nested provenance, runtime source-lock preservation, clean-source,
metadata/drift, full source validation, same-ref/protected PR, Linux Gate P,
all consumers and publication/Gate R gates remain required. This amendment is
recorded before the correction; adoption uses the established protected
amendment-first route. It does not establish a passing gate or authorize a
release identity, publication or parent-pin change. Stop for any new PCDN.

### 0.1.9 — 2026-10-13 — amended

**Author:** Codex, recording I. Abbott's acceptance of PCDN-09
**Change kind:** semantic
**Touches:** §5 source-adoption prerequisites and owning Markdown-link instruction
**Summary:** Owner admits a finite changed-document link result for this owned
Ratatui maintenance candidate, retaining inherited whole-tree failures as open.

#### Rationale

The owner accepted PCDN-09 after the unchanged `scripts/check-links.sh` returned
exit 1, without a timeout: 9,535 checks, 6,429 unique checks, 9,270 successful
checks and 255 errors across 105 inputs. All failed input bodies are byte exact
their genuine current owner HEAD: 24 unchanged A2 root inputs, one chips-child
input, 68 vendor inputs and 12 tracked Ruby-bundle inputs. The actual failed
receipt, error inventory, source identities and earlier negative results SHALL
remain retained as an OPEN documentation follow-up. The separate four-document
diagnostic passed all 23 checks; it did not qualify the failed whole-tree guard.

This admission applies only to the current RLVGL-owned Ratatui migration and
PCDN-08 candidate, anchored to its prior 44-path source freeze SHA256
`65daac9de90e4549692372fb89cd197c7b868150c13f2c7950638b6e29df6169`.
Before documentation adoption through protected PRs, freshly run the unchanged
`lychee --no-progress` executable on every document in this exact finite set:

- `AGENTS.md`, including its owning candidate-specific crossreference;
- `docs/concepts/RATATUI-00-CONCEPTS.md`;
- `docs/concepts/SCTD-04-RATATUI-RLVGL-INTEGRATION.md`;
- `docs/crates-ci/CRATES-CI-00-CONCEPTS.md`, including this amendment;
- `crates/ratatui-rlvgl/README.md`.

All five documents SHALL pass actual checks with no added filters, exclusions,
fabricated responses or ignored failures. Freeze their actual hashes and modes
and retain the actual command and receipt. Any additional Markdown edit or new
error is an owning-decision stop. Regenerate affected spec-index projections
with the unchanged canonical generator; do not edit generated files by hand.
The existing checker script remains unchanged, and its inherited whole-tree
result remains FAIL rather than an all-green receipt. Outside this exact
candidate-specific admission, the normal whole-tree instruction still applies.

Official Ratatui 0.30.2 remains unmodified at `e665c36cb14752a61cd777fbd06dbef8474f2add`.
Released A2/v0.2.7 and original parent pins remain unchanged. Selective versions
remain bridge 0.1.2, platform 0.2.7 and root 0.2.8; core remains 0.2.7, with no
other package allocation, dependency, source, fixture, API or compiler change.
The full source and remaining BSP/C3 checks, clean-source refusal, P-VCS,
P-META, P-SOURCE-LOCK, P-DIFF, the full 31-crate order, extracted predecessors,
withdrawal of preparation inputs before verification and consumers, genuine
nested provenance, all three consumers and the owned bridge boundary remain
required. No source fallback or automatic descriptor/member/target admission
is granted. Protected amendment-first source PRs, same-ref clean Linux Gate P,
separately admitted release identity/publication/Gate R and parent adoption
remain distinct gates. This amendment does not qualify those gates or close
the inherited link failures. Stop for any new PCDN.

### 0.1.10 — 2026-10-13 — amended

**Author:** Codex, recording I. Abbott's acceptance of PCDN-10
**Change kind:** semantic
**Touches:** §5 protected amendment-first adoption and owning pre-commit instruction
**Summary:** Owner admits one exact documentation-only protected amendment PR
with the inherited main snapshot failure retained as OPEN; source gates remain.

#### Rationale

The owner accepted PCDN-10 to preserve two separate protected PRs. The governing
invariant amendments SHALL be adopted first; a fully qualified implementation
PR follows from the exact adopted main commit. The admission is confined to
one documentation-only amendment PR based on genuine main
`b64ec7ec7dda87f2d30f3160bf2fb8094fd3fee2`, refreshed before any ref mutation.
An unexpected base, authored input, source requirement or failure is an owning
decision stop, not permission to rebase or widen this boundary automatically.

The retained actual `scripts/pre-commit.sh` run failed with exit 101 after
300.248 seconds: 13 of 14 compile-fail cases passed, and `scanout_front_write`
differed only in the diagnostic `FrontBuffer` lifetime spelling. That run used
main `77ac0bf3876f5c732946ed478c2e0d85d3f94e35` plus the accepted Kria manifest
postimage that became b64. Its entire platform tree and compiled source are
unchanged on b64; fixture program, expected diagnostic, harness and typed API
hashes match, as do the compiler binaries and host runtime library bytes.
This is retained actual-source causal proof, not a fresh passing main run.
The failed receipt and source identities SHALL remain OPEN and immutable.

For this one amendment PR only, the owner admits that exact inherited failed
pre-commit result in place of the otherwise required successful pre-commit
prerequisite. Its authored diff SHALL contain exactly the five Markdown paths
enumerated in amendment 0.1.9, including this disposition and the matching
AGENTS crossreference. Refreeze all five actual postimage hashes and modes,
freshly run `lychee --no-progress` on all five without added filters or ignored
errors, and prove that all compiled source, fixtures, manifests, versions,
lock bytes or absence, nested pins and release/parent refs remain unchanged
outside those five documentation paths. Review complete main-to-postimage
document differences; do not apply A2 patches blindly. The README may stage
the future carrier's documentation, but no bridge manifest, code, fonts or
other implementation input belongs in this PR.

Genuine b64 has no spec-index source or projections. No partial or transplanted
index, scanner or extra tool source is admitted in the documentation PR. Keep
the actual complete candidate's canonical index proof tied to that candidate.
Adopt and regenerate the already-approved complete A2 index and generator with
the later coherent source PR. Normal protected PR/squash rules remain required;
no admin bypass, force update or retagging is authorized. The docs-only
exception expires at adoption or any additional source/profile/error
requirement, and never applies to the following implementation PR.

The implementation PR SHALL preserve the adopted five Markdown postimages and
compose coherent A2 plus the approved owned bridge and PCDN-08 correction. All
normal source checks, remaining C3 checks, full pre-commit/prepublish, genuine
source history, metadata, checkout locks, source/content drift, P-DIFF, full
31-crate order, extracted predecessors, withdrawal of preparation inputs,
all three consumers and the owned bridge/font boundary remain required before
source adoption and clean-ref Linux Gate P qualification. No original-source
fallback or automatic descriptor/member/target admission is granted.

Official Ratatui 0.30.2 remains unmodified; released A2 and original parent pins
remain unchanged. Bridge 0.1.2, platform 0.2.7 and root 0.2.8 retain their
selective allocation, core remains 0.2.7, and other versions stay unchanged.
PCDN-09's inherited whole-tree link failures remain OPEN. This admission makes
no compiled/provider-green, Gate P, registry, release, hardware or parent
qualification claim. New release identity, publication/Gate R and parent
adoption remain separate decisions. Stop for any new PCDN.

### 0.1.11 — 2026-10-13 — amended

**Author:** Codex, recording I. Abbott's acceptance of PCDN-11
**Change kind:** semantic
**Touches:** §5 protected amendment-first documentation postimages and §15 history references
**Summary:** Keep the exact five-Markdown governing PR and correct only its
15 missing historical hyperlink destinations to immutable released-A2 sources;
a fresh passing five-document link check remains required.

#### Rationale

The owner accepted the bounded historical-link correction and requested a
release-documentation review for new features and necessary decisions before
release. The fresh unfiltered five-document check on genuine main
`b64ec7ec7dda87f2d30f3160bf2fb8094fd3fee2` failed: 26 checks, 18 unique,
11 passed and 15 missing-file occurrences named ten absent Markdown targets.
The retained failed result SHALL remain OPEN and immutable. A read-only local
prerequisite inventory reached 30 additional released-A2 Markdown documents,
a required 31st, six unvisited bodies and a host-local HTML prerequisite. That
inventory is not a closed import set and SHALL NOT be transplanted as one.

For this one protected governing PR, retain exactly the five Markdown paths
admitted by 0.1.9 and 0.1.10. Only the following 15 historical href occurrences
SHALL use the GitHub blob view in `SoftOboros/rlvgl`, pinned to the full
released-A2 commit `a2b48e108ae9e0623d2bb6217cef73f0113e8708` and their exact
tracked target paths. Preserve each link label and its surrounding decision:

- `docs/concepts/RATATUI-00-CONCEPTS.md`: one link to
  `docs/concepts/RATATUI-RETROSPECTIVE.md`.
- `docs/concepts/SCTD-04-RATATUI-RLVGL-INTEGRATION.md`: one link each to
  `docs/concepts/RATATUI-RETROSPECTIVE.md` and
  `docs/releases/v0.2.7-demo-evidence.md`.
- This document: three links each to
  `docs/crates-ci/CRATES-CI-01B-STAGING-ISOLATION.md` and
  `docs/crates-ci/ERRATA.md`; one link each to
  `docs/releases/v0.2.7-continuation-decision.md`,
  `docs/releases/v0.2.7-continuation-wave3.md`,
  `docs/releases/v0.2.7-packaging-wave4.md`,
  `docs/releases/v0.2.7-staging-20261010.md`,
  `docs/releases/v0.2.7-staging-decision.md` and
  `docs/releases/v0.2.7-staging-mechanism.md`.

Those URLs identify historical A2 documents, not adopted main implementation
or repaired historical document internals. Do not rewrite labels, delete
history, import the unclosed prerequisite chain or amend released A2. Record
this disposition and the matching AGENTS crossreference before adopting the
new five postimages; refreeze their hashes and modes and review the complete
main-to-postimage differences. No other Markdown path, scanner, index,
implementation input, manifest, font, lock, version or gitlink belongs in the
governing PR. The complete canonical candidate index remains candidate proof
and belongs with the later coherent implementation PR.

A fresh actual `lychee --no-progress` run on all five SHALL pass, without added
filters, exclusions or ignored errors. HTTP availability diagnostics do not
replace that check; a failed destination requires a stop, not a missing-link
or HTTP-status waiver. Retain every prior failed receipt. Run the unchanged
literal formatting commands and prove compiled source, fixtures, manifests,
versions, modes, locks or absence, nested pins and release/parent refs unchanged
outside the five. Unexpected base drift, input, source/profile requirement,
new error or new normative feature decision SHALL stop for an owning PCDN.

Retain 0.1.10's exact inherited main pre-commit failure as OPEN for this one
governing PR only. Keep the normal protected amendment-first PR/squash route,
with no admin bypass, force update or retagging. The exception expires at
adoption or any additional unapproved requirement and never transfers to the
following implementation PR. Review release documentation against accepted
feature decisions and actual source; do not silently ratify Draft phases,
close missing evidence or assert hardware, consumer or publication readiness.

Official Ratatui 0.30.2 remains unmodified, released A2 and original parent pins
remain unchanged, and selective versions remain bridge 0.1.2, platform 0.2.7,
root 0.2.8 and core 0.2.7 with other packages unchanged. All normal following
source, complete index, full pre-commit/prepublish, P-VCS, P-META,
P-SOURCE-LOCK, P-DIFF, 31-crate order, extracted-predecessor withdrawal,
three-consumer and bridge/font boundaries remain required. Clean-ref Linux
Gate P, separately admitted release identity/publication/Gate R and parent
adoption remain distinct gates. PCDN-09 inherited whole-tree link failures and
other retained failures remain OPEN. Stop for any new PCDN.

### 0.1.12 — 2026-10-13 — amended

**Author:** Codex, recording I. Abbott's acceptance of PCDN-12
**Change kind:** semantic
**Touches:** §5 documentation postimage timing and §6 shared-file admission receipts
**Summary:** Admit the exact eleven-file factual release-documentation refresh,
fifteen-document passing link scope and two reviewed README fingerprint values;
retain the exact-five governing PR and all source and release guards.

#### Rationale

The owner accepted PCDN-12 after the bounded public-feature and family review.
It found stale fork dependencies/imports/paths, missing owned compatibility and
portable-atomic guidance, mismatched font metrics in examples, dated version
navigation and imprecise native-versus-interpreter snapshot status. The review
selected factual documentation corrections, not new feature behavior, phase
ratification, a release identity or a registry-availability claim.

The exact authored cleanup set SHALL be:

- `crates/ratatui-rlvgl/README.md`;
- `docs/ratatui-tutorial/README.md`;
- `docs/ratatui-tutorial/01-backend-and-surface.md`;
- `docs/ratatui-tutorial/02-rendering-cells.md`;
- `docs/ratatui-tutorial/04-live-state.md`;
- `README.md`;
- `docs/CHANGELOG.md`;
- `docs/releases/owned-bridge-maintenance.md`;
- `docs/releases/v0.2.7-successor-family-state-20261013.md`;
- `docs/releases/v0.2.7.md`; and
- `docs/concepts/MPY-04-STAGE-DIRECTIONS-INTROSPECTION.md`.

Keep the first governing PR at exactly the five Markdown paths enumerated in
0.1.9. Finalize the owned bridge README's self-contained future-carrier
migration documentation, including its corrected font-metrics example, before
freezing that governing PR. Record this amendment and matching AGENTS authority
first. Its main carrier SHALL NOT link to later documentation absent from main.
Refreeze and review all five postimages and freshly pass their unchanged,
unfiltered actual link command, literal formatting and source preservation.
Keep 0.1.10's exact inherited main pre-commit failure OPEN for this governing
PR only; no other failed result is admitted there.

The other ten authored cleanup paths belong only in the later coherent
implementation PR with complete accepted A2 source/docs/index and the owned
bridge implementation. That PR SHALL preserve all five adopted governing
postimages. Explain official unmodified Ratatui 0.30.2 separately from native
core 0.1.2, native imports, the owned compatibility subset and target portability
limits. Do not add widget behavior, hardware assumptions, font repertoire or
rendering defaults merely to retain obsolete examples. Use Unreleased for the
maintenance guide and distinguish prepared package allocations from registry
availability. Add dated successor navigation; retain historical observations,
source identities, tables, measurements and failed receipts.

For this exact candidate, extend 0.1.9's changed-document admission to exactly
fifteen distinct Markdown paths: its original five union the eleven paths above,
with the bridge README overlapping. Every touched postimage SHALL freshly pass
unchanged `lychee --no-progress`, without added filters, exclusions, fabricated
responses or ignored failures. Retain the actual inherited whole-tree failure
as FAIL and OPEN; keep the checker unchanged. Freeze actual hashes and modes,
regenerate only affected projections with the unchanged canonical generator,
and extend the finite freeze to the authored inputs and changed projections.
Do not transplant index/generator source into the governing PR. Any additional
path, unexpected source/profile requirement, base drift or new error SHALL stop
for an owning PCDN; this is not general documentation or dependency admission.

The staging receipt already fingerprints both edited READMEs. Admit only the
reviewed, frozen postimage SHA-256 values at these two existing JSON pointers
in `scripts/crates_ci_workspace_contexts.json`, in the later source PR:

- `/workspaces/0/members/0/shared_files/0/sha256`, for `README.md`, replacing
  `009a30632167019925ca7c38889eac1d9301ebf3f40ddc4e3885aa66ee8bda2a`;
- `/workspaces/0/members/14/shared_files/0/sha256`, for the owned bridge README,
  replacing `7491acc1c1b72ab08e5d147cb62149f847ebd1241a12d28376a5a1c7d59d9710`.

Every other receipt value SHALL be structurally exact: same workspace identities,
descriptor hashes, paths, members, manifest hashes, target contexts, other shared
hashes and finite root48/native42 contexts. Keep staging/package checker code
unchanged. No automatic receipt refresh, wildcard, profile widening, new
workspace/descriptor/member/target, original-source fallback or baseline ratchet
is authorized. The README postimage admission does not itself qualify staging:
fresh full package/source-content/P-DIFF/predecessor/withdrawal/three-consumer
and same-ref Linux Gate P proof remains mandatory at its applicable gate.

Do not edit unchanged published core README/docstrings or other unchanged
package payloads; no code, manifest, font, lock, version, gitlink or accepted
feature contract change belongs in this refresh. The two documentation-derived
receipt hash values are the sole additional non-Markdown authored input change.
Native snapshot documentation does not qualify wire/interpreter/cross-driver
or board surfaces. MPY-06/07 remain unratified; MPY-08/09 and staging01B remain
Draft. Preserve producer production0.4.2 pins, unknown absent HSE frequency,
CCPS-specific validation and all independent hardware/provider obligations.

Official Ratatui 0.30.2, released A2 and original parent pins remain unchanged.
Keep bridge0.1.2, platform0.2.7, root0.2.8 and core0.2.7 selective allocations,
with other versions unchanged. All normal source, formatting, full pre-commit
and prepublish, P-VCS, P-META, P-SOURCE-LOCK, content/P-DIFF, full31 order,
extracted predecessors, withdrawal, three consumers and protected amendment-first
PR/squash guards remain required. New release/tag identity, publication/Gate R
and parent adoption remain separately admitted decisions after their gates.
No admin bypass, force update, retagging, failure relabeling or hardware readiness
claim is granted. Stop for any new PCDN.

### 0.1.13 — 2026-10-13 — amended

**Author:** Codex, recording I. Abbott's acceptance of PCDN-13
**Change kind:** semantic
**Touches:** §5 one governing documentation adoption and later qualification profile
**Summary:** Admit the exact retained hosted diagnostic spelling failures for
one five-document PR; admit two dated qualification inputs only in the later
coherent source PR. All source and release gates remain required.

#### Rationale and bounded documentation disposition

The owner accepted PCDN-13 after PR223's hosted CI run 38425309332 failed its
workspace test step: 11 of 14 compile-fail cases passed. Its setup script
updated nightly from Rust 1.91 to 1.101.0-nightly `e9bbadf68` (2026-10-12).
Only `dca_dbuf_use_after_lend`, `dca_ltdc_use_after_stop` and
`dca_use_after_lend` differed. Each retained E0382, identical moved values,
move/borrow positions and receiver ownership prohibition; only the explanatory
note added `rlvgl_platform::hwcore::dca::` to its type name. Retain the actual
11/14 failed result and complete diagnostic evidence as OPEN. Do not bless,
normalize, filter or relabel the failed snapshots as passing.

For the one five-Markdown governing PR223 based on genuine main
`b64ec7ec7dda87f2d30f3160bf2fb8094fd3fee2` only, the owner admits that exact
hosted result alongside 0.1.10's retained local 13/14 `scanout_front_write`
result. Hosted Gate P run 38425309292 reproduced the already OPEN PCDN-04
root rlvgl 0.2.5 `Cargo.toml.orig` payload drift; its consumers were skipped.
That remains a failed Gate P, not a source or release qualification.

Amend only this owning disposition and its AGENTS mirror, then refreeze and
review the complete five postimages enumerated in 0.1.9. Freshly pass their
unchanged unfiltered link command and literal formatting, and prove unchanged
compiled source, fixtures, manifests, versions, locks, nested pins and release
and parent refs outside the five paths. Keep the protected PR/squash route;
no administrative bypass, force update or status substitution is admitted.
This explicitly admits that documentation adoption boundary despite the
retained exact failures; all other prerequisites remain. The exception expires
at adoption. Any additional failing case, source/profile/input requirement or
base drift is a new owning decision stop. It never qualifies later source.

#### Exact later qualification-profile admission

After adoption and verification of the actual resulting main ref, the later
coherent implementation PR MAY additionally change exactly
`scripts/setup-ci-env.sh` and `.github/workflows/ci.yml` for the qualification
profile. Select `nightly-2025-07-31`: rustc 1.90.0-nightly `3048886e5` and
Cargo 1.90.0-nightly `9b296973b`. Replace floating nightly update/selection
with genuine dated installation, effective profile selection for all existing
setup callers and subsequent steps, identity logging and fail-closed checks.
Make CI's docs command use that same dated profile instead of `cargo +nightly`.
Retain recursive submodule setup, rustfmt, clippy, rust-src,
llvm-tools-preview, required targets and every existing command/failure return.
A caller's unexpected profile or unavailable component/target is a stop;
no compiler/date fallback or simulated installation is permitted.

Record actual Linux compiler, Cargo, component and target identities. The
preserved macOS profile is provenance, not proof of Linux qualification.
Pinning b64 alone is not expected to make its inherited snapshot green.
The subsequent genuine integrated source SHALL pass all 14 compile-fail
cases, complete pre-commit/pre-publish, publisher/workflow contracts and full
clean same-ref Linux/hosted Gate P, P-DIFF, archive order, extracted predecessor
withdrawal and all three consumers. Retain accepted source/provenance checks,
including the separately admitted scanout correction. Neither documentation
failure disposition transfers to this source PR. Any further mismatch or
unadmitted source, fixture, lock or guard requirement stops for a new PCDN.

The shared helper's dated selection reaches its existing container callers;
no other workflow YAML, publisher stable selection, OIDC/authentication,
trigger, container/image or qualification guard is admitted for alteration.
Keep all five adopted governing postimages and the ten later cleanup docs,
0.1.12's exact two README receipt SHA leaves and every other receipt value.
Preserve selective bridge 0.1.2, platform 0.2.7, root 0.2.8 and core 0.2.7,
unmodified official Ratatui 0.30.2, released A2/v0.2.7 and parent pins.
No new release identity, registry publication, hardware flash, phase
ratification or general CI waiver follows. Stop for any new PCDN.

### 0.1.14 — 2026-10-13 — amended

**Author:** Codex, recording I. Abbott's acceptance of PCDN-14
**Change kind:** semantic
**Touches:** §6 finite preparation activation and the protected amendment boundary
**Summary:** Activate only the existing owned-bridge to native-core preparation
edge; preserve all source, publication and verification guards.

#### Rationale and exact behavior admission

The owner authorized patching the PCDN-14 staging blocker. Genuine source
`0326c3a522d4937d310aeebbd59b5d75dd1cf116`, tree
`66ca38fd5af133a085fe6d08866b7f9d80135bca`, failed hosted Gate P run
38446207092 and clean-reference Linux Gate P at package 19, the owned bridge,
after the first 18 packages completed. Retain both actual P-ORDER failures:
`ratatui-rlvgl has nonadmitted path dependency ratatui-core`. Hosted consumers
were skipped and local consumers were not run; the full 31-package gate is
FAIL, not partially qualified.

Native `ratatui-core` is already in the 42-member admitted native context.
The explicit bridge manifest has neither a workspace section nor inherited
fields, so archive preparation does not activate that context before its normal
path dependency check. Admit only activation and receipt recording of the exact
edge specified in §6. Keep the original bridge manifest, genuine native
descriptor/member/target/shared-file identities and actual source inventories.
The native descriptor fingerprint remains
`a5007fe4cb0d9901302c5eb201941dcec82755370917144e312d2bfe9e5a6567`;
native-core member manifest fingerprint remains
`6f8222cb1d4a15490641faec42314bc8975b7e8e265f8ab2e0a3e4925ff068ca`.
The current 48 root / 42 native member policy stays unchanged. This permits no
generic admission, new descriptor/member/target or native publish-list entry.

The later bounded implementation MAY change only the existing package helper
and meaningful finite boundary tests, followed by canonical index generation.
Record the exact edge and activated context. Require positive coverage for that
edge and refusal controls for another consumer, name/path/version/dependency
kind/default-feature tuple, changed fingerprints, added membership or source
leaks. Preserve Cargo ownership of manifests, inventories and normalization,
progressive extracted predecessors, source lock bytes or absence on success
and failure, genuine nested provenance, P-VCS/P-META/P-INCLUDE/content/P-DIFF,
clean-source refusal, full package order and all three consumers. Withdraw
native/original admission inputs before normalized verification and consumers;
native-core must then resolve solely from the registry at its exact version.
An unavailable registry version or further source/lock/guard requirement stops
for another owning decision.

#### One protected two-document amendment disposition

Adopt this owning amendment and then its AGENTS mirror in a separate protected
PR on unchanged main `16a6631aae0ae0cb9917f2332414f917a69b5dca` before behavior
adoption. That PR contains exactly these two governing Markdown paths, with no
index, helper, test, workflow, source, fixture, manifest, lock, version or pin
change. The owner admits only this one documentation adoption boundary despite
independently classified inherited main failures: the retained dated local
13/14 scanout diagnostic result, floating hosted 11/14 with the exact three
DCA spelling differences recorded in 0.1.13, and OPEN PCDN-04 root 0.2.5
`Cargo.toml.orig` payload drift. Require full two-document review, fresh
applicable unfiltered link and literal-format checks, and exact unchanged
baseline custody. Preserve failed statuses and complete negative evidence as
OPEN. Any added failing case, source/profile/input requirement or base drift
stops for another owning decision. No administrative bypass, status
substitution, fixture blessing or force update is admitted.

PR223's prior exception has expired. This new two-document disposition expires
at its own adoption and never transfers to PR224 or corrected source. After
authority adoption, qualify a genuine corrected source ref with all 14
snapshots, full pre-commit/pre-publish, complete clean Linux and hosted
31-package Gate P, predecessor withdrawal and all three extracted consumers.
Preserve the failed predecessor source and its evidence.

Unmodified official Ratatui 0.30.2, eight source locks, fonts/notices, selective
bridge 0.1.2 / platform 0.2.7 / root 0.2.8 / core 0.2.7 allocations, released
A2/v0.2.7, parent pins and all other guards remain preserved. PCDN-13's genuine
dated qualification profile remains unchanged; tracking later nightly changes
requires a separately settled compiler policy. No new release identity,
registry publication, hardware qualification, phase ratification or parent
adoption follows. Stop for any new PCDN.

### 0.1.15 — 2026-10-13 — amended

**Author:** Codex, recording I. Abbott's latest-nightly policy and PCDN-15/16 acceptance
**Change kind:** semantic
**Touches:** §5 qualification/compiler freshness and three exact DCA diagnostics
**Summary:** Build main daily on newest nightly, qualify every release on most
recent nightly, and admit only three semantically reviewed diagnostic note updates.

#### Owner policy and scope

The owner specified daily main builds to catch nightly drift and clean releases
on the most recent nightly, then accepted PCDN-15. This supersedes the ongoing
nightly-2025-07-31 hold and the later-policy-pending clause. Retain all prior
amendments, dated successes and floating failures as historical evidence;
none qualifies a future release as current-latest.

Owner-accepted PCDN-16 admits exactly this owning Markdown, its AGENTS mirror,
and docs/spec-index/index/crates-ci.json plus docs/spec-index/index/_manifest.json
mechanically generated by the unchanged canonical generator in a separate
protected authority PR before implementation. No helper, workflow, fixture,
manifest, version, source lock, pin, scanner or unrelated prefix output belongs
in that PR. Its unchanged implementation uses the existing dated setup until
authority adoption; every applicable source, document and current-index guard
must pass, with no waiver or status substitution. This boundary is not latest
release proof. PCDN-16's original 19/20 index failure remains OPEN historical
evidence; regenerated current projections and passing guards provide new proof.

After authority adoption the bounded source PR MAY change the shared setup and
meaningful latest-manifest/cohort tooling/tests, add daily main CI and manual
verification while preserving PR checks, and propagate the cohort through
existing qualification callers and release freshness preflight. Resolve newest
once per workflow, install that exact date, verify actual host/compiler/Cargo,
components and required targets, and retain immutable manifest provenance.
Do not change the global/user or previously preserved default profile.
A missing component/target, older fallback, mismatched cohort, new source/profile
requirement or unadmitted failure is an owning decision stop. Reconfirm newest
at release preflight; a new cohort requires compiler-dependent requalification.

#### Exact diagnostic admission

The official 2026-10-13 manifest advertises rustc e9bbadf68, the compiler from
retained PR225 CI38450233045's actual 11/14 failure. Only the following existing
stderr postimages MAY change, after fresh same-ref newest-nightly execution and
semantic review:

- platform/tests/ui/dca_dbuf_use_after_lend.stderr
- platform/tests/ui/dca_ltdc_use_after_stop.stderr
- platform/tests/ui/dca_use_after_lend.stderr

The admitted delta is only the explanatory receiver-type path prefix
`rlvgl_platform::hwcore::dca::`. Preserve E0382, moved values, source locations,
receiver self ownership and every prohibition. Obtain exact postimages from
fresh actual diagnostics; do not substitute old logs for current-source proof.
No generic TRYBUILD overwrite, filtering, harness change, Rust-body edit or
other fixture delta is admitted. Additional mismatch or semantic drift stops
for a new PCDN. Retain the original failed result as OPEN and separately prove
all fourteen strict cases pass after the bounded correction.

After the owner's explicit newest-nightly policy clarification, generate only
the two named authority projections in the authority PR. Later bounded source
changes require their corresponding canonical projections. Require full
pre-commit/pre-publish, full clean same-ref Linux/hosted Gate P all31 packages
and all three extracted consumers, exact source/payload/P-DIFF/lock/withdrawal
provenance, publisher/workflow checks and protected adoption. No narrowed
result replaces any required guard.

Keep stable publisher selection, Trusted Publishing/OIDC, release environment,
frozen release-ref authentication prerequisites and manual continuation. Registry
Gate R remains separate; neither daily main CI nor this amendment publishes.
Preserve official Ratatui0.30.2, native-core0.1.2, original eight locks, fonts,
fixed48/42 policy, released A2/v0.2.7, parent pins and selective bridge0.1.2 /
platform0.2.7 / root0.2.8 / core0.2.7. No new tag, registry publication, hardware
qualification, phase ratification or parent adoption follows. Stop for new PCDNs.

### 0.1.16 — 2026-10-14 — amended

**Author:** Codex, recording I. Abbott's PCDN-17 acceptance
**Change kind:** semantic
**Touches:** §5 exact scanout diagnostic admission and protected source integration
**Summary:** Admit one lifetime spelling correction in the existing read-only
front-buffer diagnostic, preserving the strict prohibition and all release guards.

The owner accepted PCDN-17 after the actual clean-source newest-nightly run
passed ten of fourteen strict cases. Retain that complete failure as OPEN
historical evidence. Its three DCA receiver-path differences are already bounded
by 0.1.15; only platform/tests/ui/scanout_front_write.stderr is additionally
admitted here. Change only the headline type spelling from `FrontBuffer` to
`FrontBuffer<'a>`. Preserve E0599, the absent `cpu_slice_mut` method, source
location 33:35, the final inferred `FrontBuffer<'_>` and the read-only API.
The existing lifetime was already declared by the source; this correction adds
no lifetime behavior, mutable access, method, API or fixture Rust change.

Apply only the four captured actual postimages within these exact admissions.
Freshly run every one of the unchanged fourteen cases on the corrected genuine
source and the immutable most-recent official nightly cohort. The captured
diagnostics explain the bounded edit; they do not replace fresh execution if
the latest manifest advances. No generic TRYBUILD overwrite, case selection,
test filtering, harness edit, Rust-body change or additional diagnostic delta
is admitted. A further mismatch, semantic drift or source/profile requirement
stops for another owning PCDN.

Record this owning amendment and its AGENTS mirror, with only
docs/spec-index/index/crates-ci.json and docs/spec-index/index/_manifest.json
mechanically regenerated by the unchanged canonical generator, in the planned
normal protected source integration after this owner acceptance. There is no
second dated-result substitution, authority waiver or transferred exception.
The source integration remains bounded to the accepted shared cohort helper,
meaningful controls, six existing qualification workflows, these four stderr
postimages and their governing projections. Require all fourteen snapshots,
full source/pre-publish, complete clean same-ref Linux and hosted Gate P with
all31 packages and all three extracted consumers, publisher/cohort controls,
current canonical index, exact payload/lock/withdrawal provenance and normal
protected adoption. Keep every failed receipt OPEN; a narrowed result replaces
no required guard.

Keep daily latest-nightly main builds and most-recent-nightly release freshness,
stable publisher selection, frozen-ref authentication prerequisites, Trusted
Publishing/OIDC, release environment, manual continuation and separate Gate R.
Preserve released A2/v0.2.7, official unmodified Ratatui0.30.2/native-core0.1.2,
parent pins, original eight locks, fonts/notices, fixed48/42 policy and selective
bridge0.1.2 / platform0.2.7 / root0.2.8 / core0.2.7 allocations. No new tag,
registry publication, hardware qualification, phase ratification or parent
adoption follows. Stop for any new PCDN.

### 0.1.17 — 2026-10-14 — amended

**Author:** Codex, recording I. Abbott's PCDN-18 acceptance
**Change kind:** semantic
**Touches:** §5 newest-nightly public iterator compatibility and selective API allocation
**Summary:** Preserve the exposed wire iterator with one exact lint expectation,
allocate API 0.2.2 and admit only its necessary fingerprint and lock-node updates.

The owner accepted PCDN-18 after genuine source
13dfd3b143864ab74c6da62e078ecddc610e6cfe passed newest-nightly formatting,
all fourteen strict snapshots and strict discipline, then failed workspace
Clippy with -D warnings at api/src/protocol.rs:1442:65. The actual compiler
cohort was official nightly-2026-10-14. Retain this complete exit-101 failure
as OPEN historical evidence; it is not a passing release or substituted status.

#### Exact compatibility correction

Admit one function-scoped #[expect(clippy::chunks_exact_to_as_chunks)] with a
documented reason at OpcodeList::iter. Preserve the production method body and
public OpcodeIter::Wire(core::slice::ChunksExact<'a, u8>) payload. Replacing it
with an array-slice iterator would change the exposed public type. Preserve
native/wire ordering, little-endian decoding, length, size_hint, remainder
behavior and ExactSizeIterator. This admits no API redesign or data reinterpretation.
Global -D warnings and unfulfilled-expectation detection remain mandatory;
an absent or changed diagnostic requires review, not a permanent blanket allow.

API 0.2.1 is already published. Allocate only rlvgl-api 0.2.2 in api/Cargo.toml
and align API_VERSION.patch from 1 to 2 in api/src/lib.rs. Preserve MPY_V1 and
wire framing. Existing core, runtime-std dev and MicroPython requirements of
0.2.1 already admit this patch release; keep their manifests and published core
payload unchanged. Add meaningful public Wire construction/matching, native/wire
sequence, advancing length/size_hint, empty/remainder and advertised-version
controls only within existing api/tests/mpy_v1_golden.rs. Keep existing
assertions and golden bytes; add no Cargo target.

#### Twelve-path amendment and source boundary

Record this owning amendment and AGENTS mirror before implementation, then
mechanically regenerate docs/spec-index/index/crates-ci.json and
docs/spec-index/index/_manifest.json with the unchanged canonical generator.
Use the established protected integration route. No additional authority PR,
dated-result substitution, transferred waiver or direct main update is admitted.

The remaining eight paths are api/src/protocol.rs, api/Cargo.toml,
api/src/lib.rs, api/tests/mpy_v1_golden.rs,
scripts/crates_ci_workspace_contexts.json, Cargo.lock,
micropython/staticlib/Cargo.lock and
examples/beetle-esp32p4-idf/components/rlvgl_app/rust/Cargo.lock.
Only /workspaces/0/members/1/manifest_sha256 in the finite policy may change to
the corrected API manifest fingerprint. Admit only the local rlvgl-api node's
version from 0.2.1 to 0.2.2 in those three locks. Every other parsed lock value,
checksum and the other five governed lock bodies stays exact. Root/native
memberships remain 48/42, with no descriptor, member, target or shared-file
expansion. No other dependency minimum, package allocation or payload edit follows.

Freshly resolve the most recent official nightly cohort and qualify the genuine
corrected ref. Require all fourteen strict snapshots, the unchanged publisher
and package-boundary suites, meaningful cohort/API controls, full source and
pre-publish phases, complete clean same-ref Linux and hosted Gate P all31
packages and all three extracted consumers, current canonical projections,
source/payload/P-DIFF/lock/withdrawal/native-context custody and normal protected
adoption. Retain every failed receipt; no narrowed or older result replaces a guard.

Preserve original frozen source 13dfd3b1 and its actual failed results, released
A2/v0.2.7, official unmodified Ratatui0.30.2/native-core0.1.2, fonts/notices,
parent pins and selective bridge0.1.2 / platform0.2.7 / root0.2.8 / core0.2.7.
Keep daily newest-nightly main builds, most-recent release freshness, stable
publisher selection, Trusted Publishing/OIDC, release environment, frozen-ref
authentication prerequisites, manual continuation and separate Gate R. No
generic lint allowance, further nightly cleanup, new release identity, registry
publication, parent adoption, hardware qualification or phase ratification is
granted. Any additional failure, source/profile requirement or scope drift stops
for another owning PCDN.

### 0.1.18 — 2026-10-14 — amended

**Author:** Codex, recording I. Abbott's PCDN-19 acceptance
**Change kind:** semantic
**Touches:** §5 newest-nightly const dispatch compatibility and selective core allocation
**Summary:** Use a const-safe slice pattern in the target view, preserve its public
contract and allocate only the corrected future core payload as 0.2.8.

The owner accepted PCDN-19 after genuine source
62357e8e99b6369be97b8d6b20346d7248a9352f passed latest-nightly read-only
formatting, all three full locked metadata graphs, all 67 API golden tests,
all fourteen strict snapshots and strict discipline, then failed workspace
Clippy with -D warnings at core/src/object.rs:935:19. The actual official
cohort was nightly-2026-10-14. Retain the complete exit-101 failure as OPEN
historical evidence; it is not full source or release qualification.

#### Exact const-safe correction

Admit only the target_view production expression in core/src/object.rs.
Keep public const fn target_view(&self) -> NativeNodeView and the private
route representation unchanged. Match self.route.as_slice() directly:
the nonempty [.., target] pattern returns target.view; the empty pattern
panics with the exact existing "resolved routes contain a target" message.
Preserve last-node selection, pre-dispatch cached view semantics and the
nonempty resolved-route invariant. Change no other production method or type.

The selected genuine standard-library source makes Vec::as_slice const-stable,
while Vec const Deref remains gated by const_convert and there is no inherent
Vec::last. Merely deleting as_slice is not admitted as a const-compatible
correction. Introduce no language feature, new compiler minimum, lint
allowance or additional expectation. Global -D warnings and the existing
API's named expectation and unfulfilled-expectation guard remain unchanged.

Add meaningful controls only within the existing inline object test module:
a compiler-checked const caller, actual selected-root and deep-route final
cached views, and the exact empty-route invariant panic payload. Preserve every
original test, assertion and helper; add no Cargo target. A const caller
establishes callability, not nonempty allocated Vec CTFE evaluation.

#### Selective allocation and nine-path boundary

Core 0.2.7 is already published and remains immutable with released A2.
Allocate only the corrected future rlvgl-core payload as 0.2.8 in
core/Cargo.toml. The 27 existing dependent records use compatible 0.2, 0.2.4
or 0.2.7 minima or path-only edges; keep every dependent requirement unchanged.
Retain API 0.2.2 and its exact PCDN-18 implementation, bridge 0.1.2,
platform 0.2.7 and root 0.2.8. No blanket family increment follows.

Record this owning amendment and its AGENTS mirror before implementation,
then mechanically regenerate only docs/spec-index/index/crates-ci.json and
docs/spec-index/index/_manifest.json with the unchanged canonical generator.
Use the established protected source integration route; no additional
authority PR, dated-result substitution, transferred waiver or direct main
update is admitted.

The remaining five paths are core/src/object.rs, core/Cargo.toml,
scripts/crates_ci_workspace_contexts.json, Cargo.lock and
examples/beetle-esp32p4-idf/components/rlvgl_app/rust/Cargo.lock.
Only /workspaces/0/members/13/manifest_sha256 in the finite policy may change
to the new core manifest fingerprint. In exactly those two locks, admit only
the local rlvgl-core node version from 0.2.7 to 0.2.8. Preserve every other
parsed value/checksum and the other six governed lock bodies. Keep root/native
memberships 48/42, descriptors, targets and shared-file receipts unchanged.

Freshly resolve the most recent official nightly and qualify the corrected
genuine ref. Require the const/route controls, all 67 API goldens, all fourteen
strict cases, strict discipline and workspace Clippy, unchanged publisher,
package-boundary and cohort suites, full source/pre-publish phases and current
canonical projections. Require complete clean same-ref Linux and hosted Gate P
with all 31 packages and all three extracted consumers, source/payload/P-DIFF/
lock/withdrawal/native-context custody, freshness and normal protected adoption.
Automatic PR merge-ref integration evidence and exact head-ref Gate P evidence
retain their actual distinct provenance; relabel no source or passing result.
Retain every failed receipt; a narrower or older result replaces no guard.

Preserve frozen 62357e8e and 13dfd3b1 and their failed results, released
A2/v0.2.7 and published core 0.2.7, official unmodified Ratatui 0.30.2 and
native-core 0.1.2, fonts/notices, parent pins and every other package allocation.
Keep daily newest-nightly main builds, most-recent release freshness, stable
publisher selection, Trusted Publishing/OIDC, release environment, frozen-ref
authentication prerequisites, manual continuation and separate Gate R.
No new tag, registry publication, parent adoption, hardware qualification or
phase ratification follows. Any additional failure, source/profile requirement
or scope drift stops for another owning PCDN.

### 0.1.19 — 2026-10-14 — amended

**Author:** Codex, recording I. Abbott's PCDN-20 acceptance
**Change kind:** semantic
**Touches:** §5 newest-nightly private runtime atomic compatibility
**Summary:** Replace exactly two deprecated atomic method names while preserving
service admission and epoch behavior, with no package allocation or lock change.

The owner accepted PCDN-20 after genuine source
5d75506225e21f04a2910ba7a429a4327f47c20d passed latest-nightly read-only
formatting, three full locked metadata graphs, all 272 core library tests,
all 67 API golden tests, all fourteen strict compile cases and strict
discipline, then failed workspace Clippy with -D warnings. Exactly two fatal
deprecation diagnostics identify runtime-std/src/service.rs:892:14 in
NativeService::try_submit and :1729:10 in next_epoch. The actual official
cohort was nightly-2026-10-14. Retain its full exit-101 result, nonfatal
warnings, provenance and terminal custody as OPEN historical evidence.
These partial results do not qualify full pre-commit, Gate P or release.

#### Exact atomic spelling correction and compiler consequence

In runtime-std/src/service.rs replace only the two fetch_update method names
with try_update. Genuine selected standard-library source proves the integer
atomic fetch_update alias delegates directly to
try_update(set_order, fetch_order, f). Preserve Relaxed/Relaxed, checked_add(1),
closure retry behavior, returned previous value, NonZeroU64 conversion,
request ownership on failure, existing counter consumption, exhaustion,
epoch isolation, ticket validation, lifecycle and backpressure. Change no
other production body, helper, public API, type, test or assertion.
Introduce no lint allowance, expectation, feature, fallback or dependency.

try_update is stable since Rust 1.95. Accept this API-imposed lower bound for
the private runtime source; it is not a verified whole-crate MSRV or a new
compiler floor for public packages. Claim no historical Rust 1.90 compatibility.
Effective 0.1.15 supersedes the ongoing dated compiler hold: daily main builds
track newest nightly and every release is freshly qualified on most recent
nightly. Retain all older successes and failures as historical evidence.

The private package rlvgl-runtime-std remains 0.0.0 with publish=false and no
declared rust-version. No Cargo manifest, package version, dependency minimum,
policy leaf, target membership, shared-file fingerprint or lock update is
admitted. service.rs is neither an enumerated policy fingerprint nor an
admitted target leaf; its module remains reached through the existing library
target. Preserve core 0.2.8, API 0.2.2, bridge 0.1.2, platform 0.2.7, root 0.2.8
and every other existing allocation, all eight governed locks and 48/42 policy.

#### Exact five-path protected integration boundary

Record this owning amendment and its AGENTS mirror before implementation.
Mechanically regenerate only docs/spec-index/index/crates-ci.json and
docs/spec-index/index/_manifest.json using the unchanged canonical generator.
Those four governing paths and runtime-std/src/service.rs are the complete
five-path boundary. Use fresh owned source derived from frozen 5d755062 and
genuine normal history through the established protected source route.
No additional authority PR, dated-result substitution, transferred waiver or
direct main update is admitted.

Run unchanged complete runtime unit/integration/doc tests, including all
thirteen native-service controls and headless-owner coverage. Existing controls
cover terminal ticket accounting, Full/Closing returned ownership, FIFO and
backpressure, restart/stale epoch/ticket/record rejection, fault fencing,
lifecycle and owner destruction. Direct u64::MAX request/epoch exhaustion
coverage remains unqualified; the unchanged checked_add and selected alias
source establish arithmetic/exhaustion equivalence. Add no tests mirroring
the standard library and do not mutate the global epoch for a test.

Freshly resolve the most recent official nightly in a new private profile.
Require complete source/index/document/publisher/cohort/context/lock/payload
guards, all core and API controls, all fourteen strict compile cases, strict
discipline, workspace Clippy and full scripts/pre-commit.sh before opening a
PR. Require literal CLAUDE pre-publish phases, all-features documentation,
complete clean same-ref Linux and hosted Gate P all 31 packages and all three
extracted consumers, P-DIFF/withdrawal/native-context custody, freshness and
normal protected adoption. Automatic PR merge-ref integration and exact
head-ref Gate P keep their distinct provenance. Missing manual CI dispatch
on current main waives no guard. Preserve inherited whole-tree link failures
OPEN under the accepted dispositions and freshly pass owning changed documents
without added exclusions. An older or narrower passing result replaces no guard.

Preserve frozen 5d755062, 62357e8e and 13dfd3b1, their private profiles and all
failed receipts, released A2/v0.2.7, published core 0.2.7, unmodified official
Ratatui 0.30.2/native-core 0.1.2, fonts/notices, parent pins and all other guards.
Keep stable publisher selection, Trusted Publishing/OIDC, release environment,
frozen-ref authentication prerequisites, manual continuation and separate Gate R.
No new tag, registry publication, parent adoption, hardware qualification or
phase ratification follows. Any additional failure, input expansion, source or
profile requirement or new normative choice stops for another owning PCDN.

### 0.1.20 — 2026-10-14 — amended

**Author:** Codex, recording I. Abbott's PCDN-21 one-retry authorization
**Change kind:** semantic
**Touches:** §5 owning-document link-check retry disposition
**Summary:** Admit one identical unfiltered retry after four HTTP503 responses;
retain failure evidence and require a complete passing result.

The owner authorized one retry after the PCDN-20 five-path WIP, derived from
genuine 5d75506225e21f04a2910ba7a429a4327f47c20d, passed canonical index/diff
and eighteen cohort, six publisher and all thirty-four package-boundary
controls, then failed the required unfiltered owning-two-document link check.
Twenty checks passed; four unchanged immutable released-A2 GitHub URLs returned
HTTP503 Service Unavailable. Retain that full exit-2 command/log/duration and
the complete frozen PCDN-20 postimages and seals as OPEN historical evidence.
No link status pass, runtime qualification or publisher fault was established.

#### One exact retry, with no status or source waiver

Admit exactly one further execution of the identical command:

    /Users/iraabbott/.cargo/bin/lychee --no-progress AGENTS.md docs/crates-ci/CRATES-CI-00-CONCEPTS.md

Use the same network access and default status policy. Check the complete two
owning documents after this expressly admitted amendment; identical command
does not mean retaining the old governing postimage bytes. Freeze the new
governing postimages and prove all four failed href strings and occurrences
remain unchanged. Their released-A2 files are ERRATA.md,
v0.2.7-continuation-decision.md, v0.2.7-staging-mechanism.md and
v0.2.7-staging-20261010.md, originally at concepts lines607/646/678/710.

The retry MUST produce an actual complete PASS before any following release
guard or genuine-history operation. Accept no HTTP503, filter, ignored error,
cache substitution, URL rewrite or narrowed diagnostic in place of the whole
check. If the retry fails, stop and retain both outcomes, without another
automatic retry or recursive remediation. This disposition expires after
that retry outcome; it grants no failing source or release claim.

#### Four-path recording and preservation

Record this owning amendment and its AGENTS mirror before the retry. Regenerate
only docs/spec-index/index/crates-ci.json and docs/spec-index/index/_manifest.json
with the unchanged canonical generator. These exact four governing paths are
the complete new admission in a fresh derived checkout. Preserve the accepted
PCDN-20 runtime postimage byte-for-byte and the complete old five-path WIP/seal
as historical evidence. No Rust, test, manifest, version, dependency, lock,
policy, workflow, target, source pin or publisher-tool change is admitted.
A possible publisher cause is read-only investigation, not implementation
authority; the failed inputs here are unchanged GitHub documentation hrefs.

A passing retry permits the existing genuine-history and fresh most-recent
same-ref qualification sequence to resume. Require complete unchanged runtime
tests, core/API controls, all fourteen strict compile cases, strict discipline,
Clippy, full scripts/pre-commit.sh before opening a PR, literal CLAUDE pre-publish
phases, all-features documentation, complete clean Linux and hosted Gate P
all31 packages/all3 extracted consumers, exact context/payload/lock/P-DIFF/
withdrawal/source/profile custody, latest freshness and normal protected
adoption. Keep automatic PR merge-ref and exact head-ref evidence distinct.
Preserve inherited whole-tree link failures OPEN under their accepted
dispositions; this one retry waives no other guard or following fresh check.

Preserve genuine5d/623/13df and all old postimages/private profiles/failed
receipts, released A2/v0.2.7 and published core0.2.7, official unmodified
Ratatui0.30.2/native-core0.1.2, fonts/notices, all current allocations and
dependency minima, every governed lock, finite48/42 policy and parent pins.
Keep daily newest-nightly main, most-recent release qualification, stable
publisher selection, Trusted Publishing/OIDC, release environment, frozen-ref
authentication, manual continuation and separate Gate R. No tag, registry
publication, parent adoption, hardware/live qualification or phase closure
follows. Any additional source, URL, status-policy, profile, input or normative
requirement stops for owner disposition; any subsequent guard failure stops
for another owning PCDN.

### 0.1.21 — 2026-10-15 — amended

**Author:** Codex, recording I. Abbott's accepted PCDN-34
**Change kind:** semantic
**Touches:** §5 strict diagnostic snapshot maintenance admission
**Summary:** Admit three reviewed diagnostic-context updates in a successor
candidate; retain strict negative tests and every release prerequisite.

Permit only the added enclosing impl/method context captured by the PCDN-33
latest-nightly failure in platform/tests/ui/dca_dbuf_use_after_lend.stderr,
platform/tests/ui/dca_ltdc_use_after_stop.stderr and
platform/tests/ui/dca_use_after_lend.stderr. Preserve every existing diagnostic
line in order, E0382, moved-value/consuming-self rejection and fixture positions.
Do not change fixtures, harness, API, production code, versions or locks, and
do not use broad snapshot overwrite or diagnostic normalization.

Record this amendment and its AGENTS mirror before the correction; regenerate
only docs/spec-index/index/crates-ci.json and docs/spec-index/index/_manifest.json
with the unchanged canonical generator. These four governing paths plus the
three snapshots are the complete seven-path source boundary. Preserve frozen
67b4a3565dfa977e7057908ea46c70474d4398c5 and form a genuine successor through
the existing protected route. Bind its exact ref/tree/bodies and actual fresh
source/profile/helper receipts; do not transfer prior qualification to it.

After fresh admission on the most-recent nightly, run all fourteen unchanged
negative cases once. On success, run one complete scripts/pre-commit.sh from
phase zero with process-local RUSTC_WRAPPER empty under the accepted PCDN-33
mode. Preserve all environment, warning, timeout, capacity, native metadata,
source/profile/default and old-state guards. The focused suite replaces no full
gate. Retain failed results and keep sccache repair open; stop for any new PCDN.
All existing pre-publish, clean Linux/hosted Gate P and protected adoption
prerequisites remain mandatory. Preserve released A2, unmodified Ratatui
0.30.2, parent pins and all other guards. No release, publication or pin
adoption follows from this admission.

Attempt-specific commands, timings, compiler identities and raw failures remain
in retained release evidence. This amendment records only the accepted scope
and prerequisites; it grants no standing maintenance or retry authority.

### 0.1.22 — 2026-10-16 — amended

**Author:** Codex, recording I. Abbott's accepted PCDN-40
**Change kind:** semantic
**Touches:** §5 bounded normal BSP asset preparation correction
**Summary:** Align generated optional C-FFI declarations and calls with concrete
board-local bindings; retain normal asset preparation and release guards.

Permit the owned BSP generator to declare and reference an optional C-FFI module
only when that board's output has the concrete supported module. Preserve the
existing STM32H747I-DISCO bindings and C-HAL calls. Boards without those bindings
retain native Rust initialization, including when the crate-wide c_hal feature
is selected. Keep module declaration and all generated C-call branches
consistent; do not infer bindings from an ancestor directory, synthesize empty
bindings, or broaden C-HAL support. Preserve one-file output behavior.

Bound implementation to src/bin/creator/bsp_gen.rs and its existing inline
tests, src/bin/creator/bsp/templates/board_mod.rs.jinja and
src/bin/creator/bsp/templates/pac.rs.jinja. Document the template capability
boundary in the existing README.md helper section. Require focused checks for
present and absent bindings, retained native and C branches, unchanged concrete
H747 bindings, and generated formatter closure. Do not waive or narrow formatting.

Record this owning amendment and its AGENTS mirror before adopting the
implementation, then regenerate docs/spec-index/index/crates-ci.json and
docs/spec-index/index/_manifest.json with the unchanged canonical generator.
These four governing paths plus the four implementation/documentation paths
are the bounded source change. Preserve frozen candidate98bf768b and its failed
packaging checkout; form a genuine successor and qualify its exact source anew.

Admit the existing requirements.txt prerequisite tomli-w==1.2.0 into a bounded
private packaging Python context. Preserve original interpreter/compiler
profiles, defaults and all earlier setup results; no complete requirements or
setup replay is authorized. Capture actual selected interpreter and dependency
identities. Keep attempt-specific environment and evidence details outside
the normative source amendment.

Retain the failed Stage31 result and all partial evidence. The separate MCU
lookup failure and five explicit H7 PLL-source refusals remain reported/open;
do not invent clock sources or frequencies, change board-failure handling,
edit vendor inputs, or add board skips. Preserve all versions, dependencies,
locks, finite48/42 policy, assets policy, released A2, official Ratatui0.30.2,
vendor and parent pins. No generated asset postimage is adopted by this source
correction.

Require fresh same-ref most-recent-nightly source/profile admission, focused
regressions, all existing full pre-commit and pre-publish checks, clean Linux
and hosted Stage31 with all three consumers, and normal protected adoption.
Preserve process-local empty RUSTC_WRAPPER, the open sccache repair, strict
warnings and diagnostics, timeouts, capacity floor, native/source/profile/
default/old-state custody and every other guard. Previous candidate results
do not qualify this successor. Stop for any new PCDN. No standing retry,
publication, tag, parent adoption, hardware or phase-closure authority follows.

### 0.1.23 — 2026-10-16 — amended

**Author:** Codex, recording I. Abbott's accepted PCDN-41
**Change kind:** semantic
**Touches:** §5 existing shared README receipt admission
**Summary:** Admit only the existing root README checksum for the reviewed
PCDN-40 helper documentation; preserve every other receipt value and guard.

At /workspaces/0/members/0/shared_files/0/sha256 in
scripts/crates_ci_workspace_contexts.json, replace only
c6028e99000b07f20bce08269a27bc539b840dbb51947dc657c2321e707d3960 with
8fa6ca9b1cd6b4077c255ecba1339effeea85e2eac2171bf333d23be6842e836.
This is the reviewed README.md postimage accompanying PCDN-40. Verify that
every other receipt byte and structural value is unchanged. Keep the checker,
workspace identities, descriptor/member/manifest/target definitions, other
shared hashes and finite48/42 contexts exact. No automatic receipt refresh or
standing checksum-maintenance exception is authorized.

Record this amendment and AGENTS mirror before adopting the receipt change;
regenerate the same two canonical outputs with the unchanged generator. The
existing receipt file is the sole additional source path beyond 0.1.22, making
nine paths. Resume the accepted correction and bounded Python prerequisite
only with all existing fresh source/profile, focused, full pre-commit,
pre-publish, clean Linux/hosted Stage31, three-consumer and protected adoption
requirements intact. The checksum admission does not itself qualify packaging.

Preserve all locks, versions, allocations, frozen and failed candidates,
profiles, evidence, A2, official Ratatui0.30.2 and parent/vendor pins. Keep
existing MCU and H7 refusals open and retain every other guard. Stop for any
new PCDN; no publication, tag, parent adoption or phase closure follows.

### 0.1.24 — 2026-10-17 — amended

**Author:** Codex, recording I. Abbott's accepted PCDN-43
**Change kind:** semantic
**Touches:** §5 bounded STM32 BSP feature synchronization
**Summary:** Preserve declared family features and exact manifest bytes when
normal asset discovery requires no additions; retain strict member admission.

Permit the owned STM32 BSP feature-sync helper to retain every existing
`stm32-*` Cargo feature and its exact dependency vector while ensuring that
keys discovered in generated BSP cfg references are represented. Absence from
the current generated board set must not remove an existing declared feature.
Add only missing discovered keys, using empty vectors; preserve all existing
features, package/dependency/build-dependency data and the exact `c_hal`,
`c_hal_cm4` and `stm32-h7` vectors. When no addition is needed, leave the
manifest bytes untouched, including formatting and comments. This retains
compatibility feature names; it does not add board or C-HAL implementation.

Bound implementation and local helper documentation to
`tools/update_stm_bsp_features.py`, with meaningful focused regressions in
`tools/test_update_stm_bsp_features.py`. Require a discovered subset to preserve
all seven existing empty family keys and existing dependency vectors, an
already-covered set to leave original bytes unchanged without serialization,
and a missing-key addition to preserve every existing semantic field and
vector. A subsequent synchronization must be byte-idempotent. Exercise these
cases only in isolated temporary fixtures; focused checks replace no full gate.

Record this owning amendment and its AGENTS mirror before implementation;
regenerate only `docs/spec-index/index/crates-ci.json` and
`docs/spec-index/index/_manifest.json` with the unchanged canonical generator.
These four governing paths and the helper/test are the complete six-path
source boundary. Keep unrelated READMEs and shared-file fingerprints exact.

Keep `chips/stm/bsps/Cargo.toml` and its member fingerprint at
`/workspaces/0/members/12/manifest_sha256` in
`scripts/crates_ci_workspace_contexts.json` unchanged at
`0c81e45e101d1880a875153cab83a042d66cd7f645ca7c49d8144dc3cb8bf0ce`.
Keep the raw `P-MEMBER-CHANGED` guard, staging/package checkers, every other
receipt value and finite root48/native42 contexts unchanged. A genuinely new
effective manifest change still requires its existing owning admission; no
automatic feature admission, checksum refresh, generated manifest postimage or
baseline ratchet is authorized. Preserve normal asset generation and full
formatting, board-failure handling and the open MCU/H7 refusals; no board skip,
clock inference, placeholder binding or guard waiver is admitted.

Preserve failed candidate `c593e8d8930634ed04e3d8c2d9b2e4171809ce92`, its
failed Stage31 result and partial evidence. Form a genuine successor and
qualify its exact source through the existing same-ref most-recent-nightly
source/profile/default/native/old-state, focused, full pre-commit/pre-publish,
clean Linux and hosted Stage31/all-three-consumer checks and normal protected
route. Previous candidate results do not qualify the successor. Preserve
versions, selective allocations, locks, profiles, released A2, unmodified
Ratatui0.30.2 and vendor/parent pins. Stop for any new PCDN. No standing retry,
release/tag/publication, parent adoption, hardware or phase closure follows.

#### Rationale

The failed Stage31 run removed seven declared compatibility family features
that were absent from the generated board set, then serialized an otherwise
covered manifest. Retaining those declarations and returning before writing
when discovery adds nothing preserves the admitted manifest bytes without
weakening the member guard. Real additions remain subject to that guard and
their existing owning admission.

### 0.1.25 — 2026-10-17 — amended

**Author:** Codex, recording I. Abbott's accepted PCDN-44
**Change kind:** semantic
**Touches:** §5 current release guidance and root README shared-file admission
**Summary:** Reconcile current documentation with accepted API/core allocations
and admit only the resulting root README checksum.

Update only the current candidate statements in `README.md` and
`docs/releases/owned-bridge-maintenance.md` to reflect the already accepted
`rlvgl-api` 0.2.2 and `rlvgl-core` 0.2.8 allocations alongside `rlvgl` 0.2.8,
`rlvgl-platform` 0.2.7 and `ratatui-rlvgl` 0.1.2. Preserve published core
0.2.7 and released A2 as historical release identities. Remove the obsolete
claim that only bridge, platform and umbrella packages form the publish cohort;
the actual cohort must be established from the intended release baseline,
complete candidate diff and existing package/registry gates. The listed
allocations do not themselves assert publication or a final changed-crate list.

Label links to `docs/releases/v0.2.7-successor-family-state-20261013.md` as a
dated historical snapshot in the current guidance. Preserve that snapshot,
all earlier amendment entries and historical receipts byte-for-byte. Do not
rewrite their old allocations as if they had described this later candidate.

At `/workspaces/0/members/0/shared_files/0/sha256` in
`scripts/crates_ci_workspace_contexts.json`, replace only
`8fa6ca9b1cd6b4077c255ecba1339effeea85e2eac2171bf333d23be6842e836` with
`48d1ccf7e63162a23ccd73c29d54aff5cb6c28592cd178846637122ce7763974`,
the bounded README postimage. Every other policy byte and structural value
must remain exact. Preserve the finite root48/native42 contexts, all
descriptor/member/target/shared-file identities and strict raw drift guards.
This is one exact shared-file admission, not automatic checksum maintenance.

Record this owning amendment and the AGENTS mirror before adopting the
documentation and receipt postimages. Regenerate only
`docs/spec-index/index/crates-ci.json` and
`docs/spec-index/index/_manifest.json` with the unchanged canonical generator.
Those four governing paths, the two current documents and the receipt are
the complete seven-file boundary. Verify the current version statements
against unchanged manifests, the sole receipt-field replacement, historical
preservation and deterministic indexes; freshly check all four changed
Markdown documents without filters or ignored errors. Retain inherited
whole-tree link failures under their existing dispositions; change no checker
or waiver. Review this bounded result before full release qualification.

No implementation, test, manifest, version, dependency, lock, source snapshot,
compiler profile, workflow or pin changes follow. Preserve committed PCDN-43
`d946fa4e15980f0349dc7275f900a28bd669ac0e`, failed candidates and all evidence.
The README is a package input: its new bytes still require fresh exact-source
package/consumer verification. Preserve most-recent-nightly qualification,
full pre-commit/pre-publish, clean Linux and hosted Stage31/all-three-consumer,
protected integration and release guards. Preserve official Ratatui 0.30.2,
A2 and parent/vendor pins; stop for any new PCDN. No passing qualification,
release/tag/publication, parent adoption, hardware or phase closure is claimed.

#### Rationale

Current-facing guidance still described the earlier core 0.2.7 allocation and
three-package cohort after PCDN-18/19 accepted API 0.2.2 and core 0.2.8. Aligning
those statements prevents maintainers from treating historical allocations as
the current release plan. The root README is an admitted shared package input,
so its factual correction requires the exact checksum amendment while leaving
all other receipt values and package identity guards unchanged.

### 0.1.26 — 2026-11-14 — drafted

**Author:** RLVGL Maintainer (Claude), proposing PCDN-45 for I. Abbott's decision
**Change kind:** semantic
**Touches:** §5 compiler-lane topology (proposed item 7); proposed INV-C8 and
INV-C9; ERRATA-003
**Summary:** Proposes a stable lane alongside the ratified newest-nightly lane:
an explicit intersection set that must pass on both compilers, a named
nightly-only set, and a visible quarantine set. Effective §5 is unchanged until
PCDN-45 is accepted.

#### Problem

§5 item 6 qualifies every pull request and release on the newest-nightly
cohort only. No unit of the build is checked on stable, and nothing records
which units actually need nightly. Two consequences are on record:

- A nightly regression blocks unrelated work. Pull request 228
  (`hotfix/v0.1.9`, `826b1c7`) failed hosted `build`, `gate-p / precommit`
  and `gate-p / supplements` on 2026-11-02 after `nightly-2026-11-01`
  triggered rustc E0391 in `zbus`; the change itself is a one-line lint fix.
- A unit that builds on neither compiler is invisible. The
  `stm32h747i-disco-fatfs` job ends its build command with `|| true` and is
  `continue-on-error`, so it reports success while `core_io 0.1.20210325`
  rejects the compiler (ERRATA-003).

Local evidence on 2026-11-14, Linux container on docker-vm, source `826b1c7`
(local checks, not hosted CI):

| Unit | Stable 1.100.0 (`0ef1bc386`, 2026-11-09) | Nightly 1.102.0 (`8eb778d04`, `nightly-2026-11-13`) |
|---|---|---|
| `cargo clippy --workspace -- -D warnings`, host | pass | pass |
| `cargo check -p rlvgl-platform --lib --target thumbv7em-none-eabihf --features stm32h747i_disco,dma2d,audio,sd_storage,splash` | pass | pass |
| Same with `fatfs_nostd` | fail (`core_io` build script: "Unknown compiler version") | not run; same failure observed on nightly 1.91 (2025-08-31) |

Nightly is genuinely required by `-Zbuild-std` in
`examples/{beetle-esp32c3,beetle-esp32c6,beetle-esp32p4,beetle-esp32p4-halprobe,esp32-devkits-r,beetle-avr}/.cargo/config.toml`
and by `feature(doc_cfg)` under `cfg(all(docsrs, nightly))` in
`core/src/lib.rs:14`.

#### Proposed normative text (§5 item 7, Standards Action)

7. Compiler lanes. A *build unit* is one package × target × feature set ×
   command. Each unit CI runs belongs to exactly one set:

   - **Intersection set** — MUST pass on both the current-stable cohort and the
     newest-nightly cohort. Initial members: host workspace format, Clippy
     (`-D warnings`) and tests; the `rlvgl-platform` STM32 library check above;
     the `stm32h747i-disco` firmware build.
   - **Nightly-only set** — MUST pass on the newest-nightly cohort. Each member
     MUST name the nightly feature it uses. Initial members: the `build-std`
     examples listed above and the `--cfg docsrs --cfg nightly` documentation
     build.
   - **Quarantine set** — known failing on both lanes. Each member MUST cite an
     open errata entry, MUST run with its real exit status visible, and is
     excluded from the release decision only while that entry is open.
     Initial member: the `fatfs_nostd` firmware build (ERRATA-003).

   Membership is recorded once, in a checked-in machine-readable file that the
   workflows read; workflows MUST NOT restate it. Moving a unit from the
   intersection set to the nightly-only set requires a §15 amendment naming the
   nightly feature (Specification Required). Moving a unit into the
   intersection set is Expert Review. Adding a quarantine member requires its
   errata entry first.

   Resolve the current stable channel manifest once per workflow into an
   immutable dated cohort, with the same provenance record as the nightly
   cohort in item 6.

   On pull requests, the stable lane over the intersection set is required.
   The nightly lane still runs on every pull request and its result stays
   visible; whether it is required is decision (a) below. Every release MUST
   pass the intersection set on both cohorts and the nightly-only set on the
   newest-nightly cohort, on the exact release ref, in addition to item 6.
   The daily main build runs both lanes.

Proposed invariants:

- **INV-C8** — No intersection-set unit depends on a nightly-only feature; every
  nightly-only unit names the feature that requires nightly.
- **INV-C9** — No qualifying CI step masks its exit status (`|| true`,
  `continue-on-error`, or equivalent). A known failure is a quarantine member
  with an errata citation, not a silent pass.

Item 6 is retained unchanged: newest-nightly daily drift detection, release
qualification on the most recent nightly, immutable cohorts, fail-closed inputs
and stable publisher selection.

#### PCDN-45 — decisions requested

- **(a) Nightly on pull requests.** Recommended: advisory (visible, not
  required) for intersection units, required for nightly-only units.
  Alternative: required for all units, as today.
- **(b) Minimum supported Rust version.** Recommended: no `rust-version`
  declaration in this amendment; add a measurement step and propose a floor in
  a later amendment. §15 0.1.19 established only that the private
  `rlvgl-runtime-std` needs Rust 1.95 or later; no whole-crate floor has been
  measured. Alternative: declare a floor now and add a floor job.
- **(c) Lane-membership file.** Recommended: one file under `scripts/`, next to
  the existing cohort tooling, with a test that every CI unit is listed exactly
  once. Alternative: membership tables in this document only.
- **(d) Builder image toolchains.** Recommended: install the dated stable and
  nightly cohorts from the workflow-resolved manifests rather than the
  toolchain baked into `docker.io/iraa/rlvgl:latest` (14 months old; its
  nightly 1.91 rejects the repository's current Clippy lint names).

#### Boundary

This entry records a proposal only. No workflow, script, manifest, version,
lock, profile or pin changes until PCDN-45 is accepted. Acceptance would admit
a separate implementation commit limited to the workflows that run Rust, the
cohort helper generalized to the stable channel, the membership file and its
test, the AGENTS mirror and the regenerated indexes. ERRATA-003's fix rides on
the quarantine rule.

#### Rationale

The newest-nightly policy catches compiler drift early, which is its purpose;
it should not also be the only gate on unrelated pull requests. Declaring the
intersection makes the nightly dependency an explicit, reviewable list rather
than an implicit property of every build, and the quarantine rule removes the
one masked job without hiding its failure.

### 0.1.27 — 2026-11-14 — ratified

**Author:** RLVGL Maintainer (Claude), recording I. Abbott's acceptance of PCDN-45
**Change kind:** semantic
**Touches:** §5 item 7 (new); §9 INV-C8, INV-C9 (new); ERRATA-003
**Summary:** The owner accepted PCDN-45 as recommended. §5 item 7 and the two
invariants take effect; item 6 is unchanged.

#### Decisions accepted

- **(a)** The nightly lane is advisory on pull requests for intersection units
  and required for nightly-only units. The stable lane over the intersection
  set is required on pull requests. Both lanes are required at release.
- **(b)** No `rust-version` floor is declared now. A later amendment proposes a
  floor from measurement.
- **(c)** Membership lives in `scripts/ci_lanes.json`, executed by
  `scripts/ci_lanes.py` and checked by `scripts/test_ci_lanes.py`.
- **(d)** Builder environments install the workflow-resolved dated cohorts;
  `scripts/setup-ci-env.sh` gains a stable channel with the same provenance and
  fail-closed checks as the nightly cohort.

#### Staged implementation

Implementation lands in two stages, each in its own commit after this entry:

1. `ci.yml` units are classified and executed through the lane runner; the
   stable cohort and stable lane are added; the fatfs job becomes a quarantine
   member (ERRATA-003).
2. `creator-e2e.yml` and the Gate P / Gate R workflows are classified and given
   their stable execution.

Until stage 2 lands, those workflows remain newest-nightly-only under item 6
and are recorded in `scripts/ci_lanes.json` as staged entries. No release may be
qualified under item 7 while a staged entry remains. Required-check
configuration is set by the owner in repository settings and is not changed by
any commit.

#### Rationale

Recording acceptance before implementation keeps the authority ahead of the
change, as SBC requires. Staging bounds each implementation commit to one
reviewable set of workflows while preventing a partial lane from being cited as
release qualification.

### 0.1.28 — 2026-11-14 — amended

**Author:** RLVGL Maintainer (Claude)
**Change kind:** semantic (Specification Required under §5 item 7)
**Touches:** §5 item 7 initial membership; supersedes the initial-member list
proposed in 0.1.26; ERRATA-004
**Summary:** Records the measured initial membership of `scripts/ci_lanes.json`.
Two units proposed for the intersection set are nightly-only, each with its
named nightly dependency; four further units join the intersection set on
stable evidence.

#### Evidence

Container on docker-vm, source `826b1c7`, current stable 1.100.0 (`0ef1bc386`,
2026-11-09) and nightly 1.102.0 (`8eb778d04`, `nightly-2026-11-13`). These are
local checks, not hosted CI.

| Unit | Stable | Nightly | Set |
|---|---|---|---|
| `cargo build --workspace` | pass | (CI today) | intersection |
| `cargo clippy --workspace -- -D warnings` | pass | pass | intersection |
| `cargo test --workspace` without trybuild `ui` | pass | (CI today) | intersection |
| trybuild `ui` (`platform/tests/discipline_compile.rs`) | fail: `.stderr` mismatch | pass | nightly-only |
| strict `discipline` scanner | pass | (CI today) | intersection |
| `cargo fmt --all -- --check` | passes, ignoring three unstable options | (CI today) | nightly-only |
| `cargo doc` with `--cfg docsrs --cfg nightly` | not run | (CI today) | nightly-only |
| `rlvgl-platform` STM32 library check | pass | pass | intersection |
| `stm32h747i-disco` firmware build | pass | (CI today) | intersection |
| `fatfs_nostd` firmware build | fail (`core_io`) | fail on nightly 1.91 | quarantine (ERRATA-003) |
| vendor database build (`chipdb`) | pass | (CI today) | intersection |
| STM32 board database pipeline (`boards`) | pass | (CI today) | intersection |

#### Classification decisions

- **Formatting is nightly-only.** `cargo fmt --all` also formats local path
  dependencies, including the vendored Ratatui crates, whose
  `vendor/ratatui/rustfmt.toml` sets `format_macro_matchers`,
  `imports_granularity` and `group_imports`. Stable rustfmt ignores those
  options and so checks a different policy; passing there is not evidence.
- **Compile-fail diagnostics are nightly-only.** The trybuild snapshots in
  `platform/tests/ui/*.stderr` pin newest-nightly diagnostic text, as admitted
  in 0.1.15. The intersection test unit runs
  `cargo test --workspace ... -- --exact --skip ui`, and a separate nightly-only
  unit runs `--test discipline_compile`. The membership checker requires the
  skipped name to be defined exactly once, so the skip cannot silently drop
  another test.
- **Joined the intersection set on stable evidence (Expert Review):** the
  workspace build, the strict discipline scanner, the vendor database build and
  the board database pipeline. None uses a nightly feature.
- The `-Zbuild-std` examples named in 0.1.26 are not run by any workflow today,
  so they have no unit yet; each enters as nightly-only when a workflow adds it.
- The `polish` job is a staged entry: its condition can never be true
  (ERRATA-004).

#### Rationale

0.1.26 proposed formatting and the whole test suite as intersection units
before they were measured. Running them on stable showed that each depends on
nightly behavior that INV-C8 requires to be named. Recording the reasons before
the implementation commit keeps the membership record traceable to evidence.

### 0.1.29 — 2026-11-14 — amended

**Author:** RLVGL Maintainer (Claude)
**Change kind:** semantic (Specification Required under §5 item 7)
**Touches:** §5 item 7 stage 2 membership; ERRATA-004
**Summary:** Classifies the creator-e2e, Gate P consumer and Gate R units as
intersection members on stable evidence, records Gate P staging as a
non-compiling producer, isolates the `ci.yml` stable lane per job, and leaves
the Gate P `precommit` and `supplements` shards staged pending PCDN-46.

#### Evidence

Container on docker-vm, local checks, not hosted CI. Genuine cohort
`stable-2026-11-12` (rustc 1.100.0 `0ef1bc386`), resolved and prepared by
`scripts/setup-ci-env.sh` from the official manifest; source `5e296eb` (a
container-local snapshot of this branch, never pushed). Each command was run
once on stable, in order, in one checkout.

| Group | Commands | Stable result |
|---|---|---|
| creator-e2e | creator build and the five CLI pipeline commands | pass |
| `pre-commit.sh` phases 3 to 7 | 13 commands | 12 pass; the creator test target failed once (see below) |
| `gate_p_supplements.sh` | 38 commands | 37 pass; `--test discipline_compile` fails (trybuild `.stderr` text, as in 0.1.28) |
| Gate P staging | `crates_ci_stage.sh` (drift checks offline) | pass |
| Gate P consumers | lib-smoke, creator-cli smoke, user-sim | pass |
| Gate R consumers | lib, user-sim and `cargo install rlvgl --features creator` against crates.io | pass (rlvgl 0.2.8) |

The one creator-test failure,
`cli::bsp_gen::tests::actual_ioc_admission_follows_resolved_owner_and_pac_emission`,
also failed on `nightly-2026-11-14` in the same checkout and passed on stable
once the ignored generated chipdb assets were removed. It is a test-isolation
defect, not a compiler difference (CREATOR ERRATA-002).

The `--cfg docsrs --cfg nightly` documentation command also passed on stable:
with `--no-deps` it documents only the root `rlvgl` crate, while the
`feature(doc_cfg)` gate is in `rlvgl-core`. The unit stays nightly-only because
it is the nightly documentation configuration; its named dependency is now
stated precisely in `scripts/ci_lanes.json`.

#### Classification

- **Intersection, with stable lanes added:** `creator-e2e` (job `pipeline`);
  the Gate P consumer units `gate-p-lib`, `gate-p-creator` and `gate-p-user-sim`,
  run on stable by new `lib-stable`, `creator-stable` and `user-sim-stable`
  shards that consume the same staged package set and are required by the Gate
  P aggregate; and the Gate R units `gate-r-lib`, `gate-r-user-sim` and
  `gate-r-creator-install` (job `gate-r`, stable job `gate-r-stable`). Release
  callers (`crates-ci.yml`, `publish.yml`, `publish-continue.yml`) resolve one
  stable cohort beside the nightly cohort and pass it to Gate P.
- **Not a build unit:** Gate P `stage` runs only `cargo metadata` and
  `cargo package --no-verify`; it never invokes rustc. Its archives are
  compiler-independent and feed the consumer shards of both lanes. Recorded
  under `not_build_units` with that reason. *(Annotation, 2026-12-23, §15 0.1.49:
  "it never invokes rustc" is inaccurate. Staging `rlvgl-chips-stm` runs
  `scripts/stm32_afdb_pipeline.sh`, which runs `cargo test`.)*
- **Still staged:** Gate P `precommit` and `supplements`. Their commands live in
  `scripts/pre-commit.sh` and `scripts/gate_p_supplements.sh` and mix
  intersection and nightly-only commands. Giving them a stable lane without
  restating commands requires changing those scripts, which 0.1.27 did not
  admit; see 0.1.30. No release qualifies under item 7 until they are
  classified.
- **`ci.yml` stable lane per job:** the single stable job becomes a matrix over
  the four `ci.yml` jobs with intersection units, so each runs in a fresh
  checkout as its nightly job does. The generated chipdb assets written by the
  `chipdb` and `boards` units otherwise change what later creator tests read.
- **ERRATA-004:** the unreachable `polish` job is removed. The Gate P
  `precommit` shard already runs `scripts/pre-commit.sh` on pull requests.

Workflow helpers copied from the workflow revision into Gate P shards now
include `scripts/ci_lanes.py` and `scripts/ci_lanes.json`, so a frozen release
source is executed by the workflow revision's membership record. The runner
executes in the current checkout for that reason.

#### Rationale

Each new stable lane runs an existing command unchanged, so the classification
rests on direct stable evidence and keeps the nightly path identical. Gate P's
aggregate requires the stable consumer shards, which ties release
qualification to stable consumers of the exact staged packages that publication
would upload.

### 0.1.30 — 2026-11-14 — drafted

**Author:** RLVGL Maintainer (Claude), proposing PCDN-46 for I. Abbott's decision
**Change kind:** semantic
**Touches:** §5 item 7 for the Gate P `precommit` and `supplements` shards;
`scripts/pre-commit.sh`; `scripts/gate_p_supplements.sh`
**Summary:** Proposes how the last two staged Gate P shards get a stable lane.
Effective behavior is unchanged until PCDN-46 is accepted.

#### Problem

The two scripts are the full pre-commit and release-supplement gates. They
mix units that pass on stable with three nightly-only commands: formatting
(vendored Ratatui rustfmt options), the trybuild `ui` test (inside
`cargo test --workspace` in `pre-commit.sh`, and as `--test discipline_compile`
in the supplements) and the nightly documentation build. Item 7 forbids
restating commands in workflows, and the scripts are not inside the 0.1.27
implementation boundary. `scripts/pre-commit.sh` is also the local developer
entry point named in `AGENTS.md`.

#### PCDN-46 — decision requested

- **(a) Recommended: move the commands into `scripts/ci_lanes.json`.** Each
  script line becomes a unit under jobs `precommit` and `supplements` of
  `gate-p-shards.yml`, keeping its order. Both scripts become thin entry points
  that call the runner with fail-fast, choosing the lane from
  `RLVGL_COHORT_CHANNEL` or from `rustc -V`. Add `precommit-stable` and
  `supplements-stable` shards required by the Gate P aggregate. The
  `test_release_full_source_guards` and `test_frozen_graph` checks then read
  the commands from the membership record instead of the scripts.
- **(b) Alternative: keep the scripts whole as nightly-only units** naming
  their nightly dependencies, and add stable coverage only for the commands
  already covered elsewhere. This leaves about 45 commands, including every
  vendor BSP compile-verify, without a stable run.

Either way the full nightly gate is unchanged. Option (a) also changes the
local `pre-commit.sh` from a straight script into a runner call.

#### Rationale

Option (a) is the only one that satisfies item 7 for the whole release gate
without restating commands. The scripts are guarded release inputs, so the
change needs an explicit owner admission rather than riding on stage 2.

### 0.1.31 — 2026-11-14 — ratified

**Author:** RLVGL Maintainer (Claude), recording I. Abbott's acceptance of PCDN-46
**Change kind:** semantic
**Touches:** §5 item 7; `scripts/pre-commit.sh`; `scripts/gate_p_supplements.sh`;
Gate P `precommit` and `supplements` shards
**Summary:** The owner accepted PCDN-46 option (a). The commands of both scripts
move into `scripts/ci_lanes.json`; the scripts become runner entry points; Gate
P gains stable shards for them. This admits that implementation.

#### Decision and admitted boundary

Each script line becomes one unit, keeping its exact command text and order, so
the commands named in the `CLAUDE.md` pre-publish phases still appear verbatim.
The units go under jobs `precommit` and `supplements` of `gate-p-shards.yml`,
except the three nightly-only commands (formatting, the trybuild `ui` test and
the nightly documentation build), which go to one Gate P `nightly-only` job.
That keeps one set per job. The `ui` test, which appeared in both scripts, is
one unit.

Gate P adds the `nightly-only`, `precommit-stable` and `supplements-stable`
shards. The aggregate requires all of them, and `stage` still waits for every
nightly source guard (`precommit`, `supplements`, `nightly-only`) as before.

`scripts/pre-commit.sh` stays the local entry point named in `AGENTS.md`. It
selects the lane from `RLVGL_COHORT_CHANNEL`, or from `rustc -V` when unset,
runs with fail-fast as before, and on nightly also runs the Gate P nightly-only
units, which adds the nightly documentation build to a local run.
`scripts/gate_p_supplements.sh` runs the `supplements` job the same way. The
publish and nightly-cohort tests read the commands from the membership record
instead of the scripts, with the same coverage assertions.

Admitted paths: the two scripts, `scripts/ci_lanes.json`, `scripts/ci_lanes.py`,
`.github/workflows/gate-p-shards.yml`, the three CI-script test files, this
document, its `AGENTS.md` mirror and the regenerated indexes. No compiled source,
manifest, version, lock or other workflow changes.

#### Rationale

Moving the commands is the only way to give the whole release gate a stable
lane without restating them, which item 7 forbids. Keeping exact command text
preserves the existing pre-publish coverage check unchanged in substance.

### 0.1.32 — 2026-11-14 — editorial

**Author:** RLVGL Maintainer (Claude)
**Change kind:** editorial (verification record; no normative change)
**Touches:** none
**Summary:** Records local end-to-end evidence for the 0.1.31 implementation
(`dcceabf`).

On docker-vm, in a container-local snapshot of `dcceabf`'s tree (never pushed),
from a fresh checkout state before each run:

- `scripts/pre-commit.sh` on the genuine `stable-2026-11-12` cohort: all 16
  `precommit` units pass, including the creator tests that had failed only in a
  checkout contaminated by regenerated chipdb assets (CREATOR ERRATA-002).
- `scripts/gate_p_supplements.sh` on the same cohort: all 36 `supplements`
  units pass.
- The Gate P `nightly-only` job through the runner on the genuine
  `nightly-2026-11-14` cohort: formatting, the trybuild `ui` test and the
  nightly documentation build pass.

These are local checks, not hosted CI. No hosted Gate P run of the new shards
exists yet.

### 0.1.33 — 2026-11-14 — amended

**Author:** RLVGL Maintainer (Claude), recording I. Abbott's acceptance of DISCO
EOQ-002-ERRATA-004 and EOQ-003-ERRATA-004
**Change kind:** semantic
**Touches:** §5 release package allocations; `scripts/crates_ci_workspace_contexts.json`
manifest, descriptor and shared-file receipts; Gate R consumer requirements
**Summary:** Admits the 0.3.0 release line forced by DISCO ERRATA-004's breaking
safety change, and exactly the receipt values those manifests and the root README
change.

#### Allocations

The owner approved the minimal API change in DISCO ERRATA-004 (EOQ-002) and its
version cascade (EOQ-003). `rlvgl-platform` becomes 0.3.0. `rlvgl-widgets` (whose
public API uses platform types), `rlvgl-ui` (which re-exports widgets types) and
`rlvgl` (which re-exports all three) become 0.3.0. `rlvgl-app-disco-demo`
becomes 0.3.0 because its public API uses `rlvgl_platform::Screen`;
`rlvgl-app-demo` becomes 0.2.6 because only its requirements change. The earlier
owned-bridge allocations (`rlvgl-api` 0.2.2, `rlvgl-core` 0.2.8, `ratatui-rlvgl`
0.1.2) are unchanged and ship in the same line.

#### Admitted changes

- Package versions in `Cargo.toml`, `platform/`, `widgets/`, `ui/`,
  `examples/apps/demo/` and `examples/apps/disco-demo/` manifests as above.
- Requirements on those crates updated to the new versions in the same
  manifests and in `examples/apps/sctd-demo/` and `runtime-std/`; the Gate P/R
  consumers `consumers/lib-smoke` and `consumers/user-sim` move from `"0.2"` to
  `"0.3"`.
- `Cargo.lock` and `examples/beetle-esp32p4-idf/components/rlvgl_app/rust/Cargo.lock`
  regenerated with `cargo update --workspace`; only the six bumped packages change.
- `README.md`'s current-release paragraph and install snippet, and the
  allocation table and order in `docs/releases/owned-bridge-maintenance.md`.
- Exactly these receipt replacements; every other receipt byte, the Ratatui
  workspace, all targets and every other member stay exact:

| Receipt path | Old | New |
|---|---|---|
| `/workspaces/0/descriptor_sha256` | `ddb1ee0b32907519e0bf804b158e2494090e1b14b634868b0efb4f63776a2c3e` | `862532c29d3abfa8e597c76ef6b6825142e15617312f65b7bbc83dd731fe704c` |
| `/workspaces/0/members/0/manifest_sha256 (rlvgl)` | `ddb1ee0b32907519e0bf804b158e2494090e1b14b634868b0efb4f63776a2c3e` | `862532c29d3abfa8e597c76ef6b6825142e15617312f65b7bbc83dd731fe704c` |
| `/workspaces/0/members/0/shared_files/0/sha256 (README.md)` | `48d1ccf7e63162a23ccd73c29d54aff5cb6c28592cd178846637122ce7763974` | `7457f0b7d3e75d8f91c88c63bed545682b1b5c724ca82b5fdce685d0f8987ed6` |
| `/workspaces/0/members/22/manifest_sha256 (rlvgl-app-demo)` | `6845affe15244e3a10c861b402f22dd7debdf4262926296117b363cbe7b3825d` | `084b7fb44a34694c4c7ac38ebd4bbd1f93870cce63e2f52c74787dd07c957293` |
| `/workspaces/0/members/23/manifest_sha256 (rlvgl-app-disco-demo)` | `db4ae967a43f97492c70094fe8d0631b2af5cad28d3ee0bba594880a62089ddb` | `eaa5367ca1ce7f9b652961685f0fa9bc89eafcd980c8f31495fc120d3d19c2f6` |
| `/workspaces/0/members/25/manifest_sha256 (rlvgl-app-sctd-demo)` | `26548e5775a322b3d4714bd7e441edcbdf0f4acde13ffb5a447b0f8116be6280` | `d21d0d318378eafcaefea6ea86931fda106fe12d8c088ce0b29a93c1e2ac4c30` |
| `/workspaces/0/members/41/manifest_sha256 (rlvgl-platform)` | `27ac01c83570036e437abd7f9b60eb74f1bba0358c568f06a634a4918ff07e61` | `41a1b3958689853a45296e10b5bb859bf185347b362e39ba2440f9ddf0de484c` |
| `/workspaces/0/members/44/manifest_sha256 (rlvgl-runtime-std)` | `a1dba0603f764af250fd1e2c7840e41fed5666d409d75893be885d4763f2b406` | `1f338665a158a0a3bda27f638873a4750ec881a50e26cfd0de913ce66a4e3163` |
| `/workspaces/0/members/46/manifest_sha256 (rlvgl-ui)` | `552b13f8b542ec1cf46abe86891e7c31631bcfc470eb940ce067376303f8fb24` | `6530cf125f75b37dffdef7d876b2ac2512d9267a9d2512aa16ef0f3ced76a123` |
| `/workspaces/0/members/47/manifest_sha256 (rlvgl-widgets)` | `e90d1cf024333b4e25ed8ace714ee7126efa506640781a418aa270db7a5fbfab` | `cb7a7579242aaf08ffdb6f8b085d3e41c5adac1d88694e3f8ee3663c0e56dcfa` |

#### Consequences and verification

Gate R builds the consumers against crates.io. With `"0.3"` requirements it stays
red until the 0.3.0 crates are published; that red is the truthful registry state
under Gate R's no-silent-skip rule, as with v0.2.2. Release qualification still
requires full Gate P on both lanes on the exact release ref, which these
receipt values make possible (`P-MEMBER-CHANGED` otherwise refuses the changed
manifests). No tag or publication follows from this amendment.

#### Rationale

`rlvgl-platform`'s raw-pointer APIs becoming `unsafe fn` is breaking, and three
published crates expose its types, so the release must be a new 0.x minor. The
receipt admission is exact rather than a checksum refresh, matching 0.1.25.

### 0.1.34 — 2026-11-14 — drafted

**Author:** RLVGL Maintainer (Claude), proposing PCDN-47 for I. Abbott's decision
**Change kind:** semantic
**Touches:** §5 item 7 (the "no `rust-version` floor" sentence); publishable
package manifests; `scripts/ci_lanes.json`; `scripts/crates_ci_workspace_contexts.json`
manifest receipts; CRATES-CI ERRATA-005
**Summary:** Records the minimum-Rust-version measurement that PCDN-45 (b) called
for and proposes a declared floor with a floor check. Effective behavior is
unchanged until PCDN-47 is accepted.

#### Measurement

On docker-vm, in a container-local snapshot of `4797128`'s tree (never pushed),
each of the 31 publishable packages was checked with
`cargo +<version> check --locked -p <package>` (default features, host target,
committed `Cargo.lock`), searching official stable releases 1.85 through 1.100.
1.85 is the lowest release that accepts edition 2024. `rlvgl-platform` was also
checked with `--lib --target thumbv7em-none-eabihf --features
stm32h747i_disco,dma2d,audio,sd_storage,splash`.

| Lowest passing release | Packages | Reason below it |
|---|---|---|
| 1.88 | `rlvgl`, `rlvgl-core`, `rlvgl-api`, `rlvgl-widgets`, `rlvgl-ui`, `rlvgl-platform` (host and board), `rlvgl-playit`, `rlvgl-micropython`, `rlvgl-fs-sim`, `rlvgl-app-demo`, `rlvgl-app-disco-demo`, `ratatui-rlvgl` | `let` chains (E0658), first in `rlvgl-core`; `ratatui-rlvgl` declares 1.88 |
| 1.85 (lowest tried) | `rlvgl-audio-meters-core`, `rlvgl-i18n`, `rlvgl-kria-i2c`, the four `rlvgl-device-*` crates, `rlvgl-bsps-stm`, `disco-assets` | Edition 2024 needs 1.85 |
| 1.85 or lower (edition 2021, not searched below 1.85) | `rlvgl-decomp` and the nine `rlvgl-chips-*` crates | — |

Two packages already declare a floor: `ratatui-rlvgl` declares 1.88, which
matches; `rlvgl-playit` declares 1.85 but cannot build below 1.88 because its
dependency `rlvgl-api` uses `let` chains (`api/src/protocol.rs:4452`). That false
declaration is CRATES-CI ERRATA-005.

Limits: one feature set per package (the defaults, plus the board set for
platform), and the committed lockfile. A consumer that resolves newer
dependency releases may need a newer compiler; Cargo's resolver only avoids
that when the consumer declares its own `rust-version`.

#### PCDN-47 — decisions requested

- **(a) Floor value.** Recommended: declare `rust-version = "1.88"` on every
  publishable package, through `[workspace.package]` and
  `rust-version.workspace = true` where the package already inherits workspace
  fields. One number for the whole line is what users read, 1.88 is the floor
  of every crate that depends on `rlvgl-core`, and it fixes ERRATA-005.
  Alternative: declare each package's own measured floor (1.85 for the 19
  independent crates), which is more precise but means 2 numbers to keep true.
- **(b) Floor check.** Recommended: one `ci.yml` job, a third lane named
  `floor`, that installs the declared release and runs
  `cargo check --locked` for every publishable package plus the platform board
  set, required on pull requests. Without it the declaration can go false again,
  as `rlvgl-playit`'s did. Alternative: declare only, and re-measure before each
  release.
- **(c) Cleanup of new-lint fixes.** Recommended: Clippy fixes that rely on
  a standard-library API newer than the declared floor are not allowed without
  raising the floor through this section. `8004222` (`as_chunks`, 1.88) is
  within the proposed floor.

#### Boundary

This entry records a proposal and its evidence only. No manifest, receipt,
lockfile or workflow changes until PCDN-47 is accepted. Acceptance would admit
a separate implementation commit limited to the publishable manifests, the
exact receipt replacements those manifests cause, `scripts/ci_lanes.json` and
its runner and test if (b) is accepted, `ci.yml`, the `AGENTS.md` mirror and
the release record.

#### Rationale

PCDN-45 (b) deferred a floor until it was measured. The measurement shows a
single effective floor for the main crate line and one published declaration
that is already wrong, so declaring the floor and checking it is cheaper than
leaving users to find it from compile errors.

### 0.1.35 — 2026-11-14 — ratified

**Author:** RLVGL Maintainer (Claude), recording I. Abbott's acceptance of PCDN-47
**Change kind:** semantic
**Touches:** §5 item 7 (declared floor and floor lane); publishable package
manifests; `scripts/crates_ci_workspace_contexts.json` manifest and descriptor
receipts; `scripts/ci_lanes.json`; CRATES-CI ERRATA-005
**Summary:** The owner accepted PCDN-47 as recommended: one declared floor,
Rust 1.88, for every publishable package; a required floor lane; and no
fix that needs a newer compiler than the floor without raising it here first.
§5 item 7 now states these rules.

#### Decisions accepted

- **(a)** Every publishable package declares `rust-version = "1.88"`. The
  workspace has no `[workspace.package]` table, so each manifest carries the
  field. `ratatui-rlvgl` already declares `1.88.0`, which is the same floor,
  and is not edited. `rlvgl-playit` changes from 1.85 to 1.88.
- **(b)** A floor lane: a fourth set, `floor`, in `scripts/ci_lanes.json`, run
  by `scripts/ci_lanes.py run --channel floor` after
  `scripts/msrv_floor.py prepare` installs the declared release. The new
  `scripts/msrv_floor.py check` unit refuses packages that declare no floor
  or different floors, refuses to run on any other compiler, and runs
  `cargo check --locked -p <package>` for every publishable package. A second
  unit checks `rlvgl-platform` with its board feature set. The `ci.yml` job
  `floor` is required on pull requests (owner sets required checks).
- **(c)** A fix that relies on a newer compiler or standard-library API than
  the declared floor needs a floor change here first.

#### Admitted changes

- `rust-version = "1.88"` in the 30 publishable manifests other than
  `ratatui-rlvgl`, inserted after `edition` (replacing 1.85 in `playit/`).
- `scripts/ci_lanes.py`: the `floor` set and channel; floor units run only on
  the floor lane and must not use nightly features (INV-C8 applies); a floor
  lane call must select its own job and follow `msrv_floor.py prepare` without
  a dated-cohort prepare. `scripts/ci_lanes.json`: the two floor units.
- `scripts/msrv_floor.py` and `scripts/test_msrv_floor.py`; floor controls in
  `scripts/test_ci_lanes.py`; the `ci.yml` `floor` job and the new test in
  `publish-contracts`.
- Exactly these receipt replacements; every other receipt byte, the Ratatui
  workspace, all targets and every other member stay exact:

| Receipt path | Old | New |
|---|---|---|
| `/workspaces/0/descriptor_sha256` | `862532c29d3abfa8e597c76ef6b6825142e15617312f65b7bbc83dd731fe704c` | `47ff8a84636e46c0f886fd35be53111874ef4c9d900e15769df7cfc4613fe991` |
| `/workspaces/0/members/0/manifest_sha256 (rlvgl)` | `862532c29d3abfa8e597c76ef6b6825142e15617312f65b7bbc83dd731fe704c` | `47ff8a84636e46c0f886fd35be53111874ef4c9d900e15769df7cfc4613fe991` |
| `/workspaces/0/members/1/manifest_sha256 (rlvgl-api)` | `82d1bc354b7d9b54bb617bca50519857068dcdaa5155428d48b54a17c4187f0e` | `e8ea7d7f938d412dfd2d742f239dad7c3c6bd2b1c5b89ad9a640024f637ae363` |
| `/workspaces/0/members/2/manifest_sha256 (rlvgl-audio-meters-core)` | `75d73b0d77c27348d09cb6922ddefef036ae10cb6438932145ddc7313e440183` | `191f2e708a34b53ed3a0fe52fc89e7c92a7cd6102fd864d65a0c33e19eaa787b` |
| `/workspaces/0/members/3/manifest_sha256 (rlvgl-chips-esp)` | `0780680ef692a10b2a61411194ac188de4938f1a7d00ef80063bf21553b1596d` | `02871c3d529fb755812e8d6a602ce5fa71d1f2dfad871d270b7cb73efe4073e1` |
| `/workspaces/0/members/4/manifest_sha256 (rlvgl-chips-microchip)` | `bb81dbe31cc991035356b725034c89a5ebba5ae634d254841d20c00c91c5b3dd` | `64c078cfafd931f75ee951c9f8c3d1b445878f65b9fc4e87f14ce33c5c47e456` |
| `/workspaces/0/members/5/manifest_sha256 (rlvgl-chips-nrf)` | `645a111588a6ae058004118ddb60538154bb52dc6a411897fcb3d2100862b599` | `26bd22564921ff2fbe825dd1043114a84f1ed430916f1c0226145461e56218e5` |
| `/workspaces/0/members/6/manifest_sha256 (rlvgl-chips-nxp)` | `ae53feab7ae71a3b85ef3f5aeffeb066d0bfa47affadeb6dc7ef32e08231b75a` | `5c5a1bd0f0c5b574f48c17dc9ab84786db59e9ef5f2923fd15175c89f60a2f58` |
| `/workspaces/0/members/7/manifest_sha256 (rlvgl-chips-renesas)` | `9ec781640c61a286daaef850132617f8954023bcb39cd8fe252577bd03f6ac65` | `28eb1ecbd9a50ff79ec6af2a9bc32fe018b58fa91a6f6d497483010737632ca6` |
| `/workspaces/0/members/8/manifest_sha256 (rlvgl-chips-rp2040)` | `ddeb21e284177397c61fba59b31cbb0320e08255f287868f9e5f4c717b9b7eed` | `d59472caa281d6b6e6165c16a60c6c9afe5d5c6547043f8cc9d3b06739b715a4` |
| `/workspaces/0/members/9/manifest_sha256 (rlvgl-chips-silabs)` | `e30e3a44a4d6a47d55b941192b57c954c94d94c6a2e57a37e5caa2c52c66fd63` | `e88a346490986545db54dccce218192c6c56cbb7d7963651772d12400f7f404f` |
| `/workspaces/0/members/10/manifest_sha256 (rlvgl-chips-stm)` | `41ce21de0af2c6e3d1c1db88a2953bdac0f05ced14f73d3f61cc797d3453b9fe` | `80d3e5656735c2be6662b51fcb8424b95dfba6260944012f6ae579f4f0fd2d42` |
| `/workspaces/0/members/11/manifest_sha256 (rlvgl-chips-ti)` | `ab61361c72cefaf27b9c8b90da985f792afea12337f9e556ffb933550b01b368` | `53f6682d7142c3fb7ebf4c4378e6f54f5eb1ef3e511f36a710d0f975d2cabba3` |
| `/workspaces/0/members/12/manifest_sha256 (rlvgl-bsps-stm)` | `0c81e45e101d1880a875153cab83a042d66cd7f645ca7c49d8144dc3cb8bf0ce` | `8188bf53cda085a06a4e2d475cade805f191967405d68e0ca3e22c1eb2b71dfb` |
| `/workspaces/0/members/13/manifest_sha256 (rlvgl-core)` | `158570fcf65dc9e9058835c6a7eaa8fd867a07833bfcaad89117a71ce1d514b4` | `6dd5e88ce959c0f5d8a42d0197289f00d0085c95973c1acc5a408bb099f9f4cd` |
| `/workspaces/0/members/15/manifest_sha256 (rlvgl-device-pcm3168a)` | `983ecbd0ed6ba687ae872780fee822af70a5bdda57808b371fd0c4ca5e2165a7` | `177115007810ba10159eee71026bb5b78985ded384ad598caee122884e2d766a` |
| `/workspaces/0/members/16/manifest_sha256 (rlvgl-device-ptn3460)` | `3a40fdf525c4c027ab973786afb14990b87a7675e257be20ee545bee68eba35e` | `8580ab3ee202161b2370079605d4c5a1712f047001ac25d5051af2f673d75148` |
| `/workspaces/0/members/17/manifest_sha256 (rlvgl-device-stts22h)` | `6cb6123fa113b870f3f733356187cbf07ac8154a14f3eccb8f93e188229a1cda` | `fd4d5a351bc78f237a018b32bfe4f63762f3d579d8340ab6cc5d73e0ed378287` |
| `/workspaces/0/members/18/manifest_sha256 (rlvgl-device-veml3235sl)` | `1e34e6c7dc156b26d68850907add46c95a758ef31b15e5eeabefb0e25929439d` | `702e7d3fd3be997d9c3565b1e532e8e33d6a91eeceb8928dc5c798962ca2a5da` |
| `/workspaces/0/members/20/manifest_sha256 (rlvgl-kria-i2c)` | `447e1caa451f1005e854a265fe1cb023c6f674f302ab8bf7fd0a38dc71354cf5` | `f1f94e06aaf3b31cf7d0dcfcdafb4f303c9bfd18ee4a766c9f29fa1a2427e734` |
| `/workspaces/0/members/22/manifest_sha256 (rlvgl-app-demo)` | `084b7fb44a34694c4c7ac38ebd4bbd1f93870cce63e2f52c74787dd07c957293` | `9929b9e71435fc3c938b1ca48210bb531eb9748674355a4532d159d233ac4503` |
| `/workspaces/0/members/23/manifest_sha256 (rlvgl-app-disco-demo)` | `eaa5367ca1ce7f9b652961685f0fa9bc89eafcd980c8f31495fc120d3d19c2f6` | `723888b416c2840cb41f28ef6ca86168667f9ba35e5cfab81f7070b6f67d9e59` |
| `/workspaces/0/members/35/manifest_sha256 (disco-assets)` | `48239ddbb1a3079e0dc165b4f622850abb38293984e1ceee29d5c1222b2a5e4a` | `41a2e8b2d02710c4bfa36edbbcb3b3121b7d6b82069d6a1740510217f4c2a638` |
| `/workspaces/0/members/36/manifest_sha256 (rlvgl-fs-sim)` | `b043c4d35633a2ac84bc263006c6cfb79ca0ebf3e7678133e4c33aa7c59edc95` | `2e4c191c50506afc74b2f1876259c65c687dc7959bb8e5e29960d4dd1a8eea32` |
| `/workspaces/0/members/37/manifest_sha256 (rlvgl-i18n)` | `0bbe466c342afbaa5c102048b11869e37c8d75855500e02d4acf20fc37fca886` | `5a3741f34e71db7126c1185177ecf4396376ef155a26f9cc7ff54c4a0675eeb0` |
| `/workspaces/0/members/38/manifest_sha256 (rlvgl-micropython)` | `90394d56e8f9e27ad6030673f2f96ba010d64adae34c578c5e21b36047ad7f35` | `56ac9b3dde111f33dfe8f4f5c2ef87c984de3fa1e39daeb10da9fb9650f815fc` |
| `/workspaces/0/members/41/manifest_sha256 (rlvgl-platform)` | `41a1b3958689853a45296e10b5bb859bf185347b362e39ba2440f9ddf0de484c` | `3418cd4ae57ff4c8dfe308cce12f3ead1b35e56b2e797bf3bb8beb97a7c67aac` |
| `/workspaces/0/members/42/manifest_sha256 (rlvgl-playit)` | `d68658d661443f545fbf4421611b2f6d9b904071ef816c6090d9c324b67b41f6` | `4690fc7b1213bfeece076e5f7cdfb83091fe705e757547cd42b3efc2d97665ec` |
| `/workspaces/0/members/43/manifest_sha256 (rlvgl-decomp)` | `41ed30a06e10602dc2512e6872e404bee97ccbae80f6cfa00a58c6ed6eb70269` | `638c9884d5b1d2dcb11b793e53861d1db9af8ba956d6b10ae462ca497e6534fa` |
| `/workspaces/0/members/46/manifest_sha256 (rlvgl-ui)` | `6530cf125f75b37dffdef7d876b2ac2512d9267a9d2512aa16ef0f3ced76a123` | `e5583515a0124ae943513c010ab5e07ef2683f35d10d5b7581b4b06c76d05e56` |
| `/workspaces/0/members/47/manifest_sha256 (rlvgl-widgets)` | `cb7a7579242aaf08ffdb6f8b085d3e41c5adac1d88694e3f8ee3663c0e56dcfa` | `fd0b0862f122bf8a007a467136b8923b309534a074afcedd0d5952d999c7fd28` |

#### Consequences

The declaration reaches crates.io only for packages published at a new
version. In this line that is the 0.3.0 set, `rlvgl-app-demo` 0.2.6, and any
package later allocated a new version. Packages left at a published version
keep their published manifests; the drift check ignores `Cargo.toml`, so it
does not require a bump for this field. `rlvgl-playit` 0.2.4 on crates.io
still declares 1.85, so CRATES-CI ERRATA-005 stays open until a new
`rlvgl-playit` version is published; allocating it is a separate owner
decision.

#### Rationale

The 0.1.34 measurement found one floor for the main line and one false
published declaration. Declaring it and checking it on every pull request
keeps it true; one number is what users read.

### 0.1.36 — 2026-11-14 — drafted

**Author:** RLVGL Maintainer (Claude), proposing PCDN-48 for I. Abbott's decision
**Change kind:** semantic
**Touches:** §5 item 7 (declared floor); §15 0.1.35 Consequences; CRATES-CI
ERRATA-006; package version allocations
**Summary:** 0.1.35's implementation fails the Gate P drift check for 22
packages already published at their current versions, contrary to its
Consequences paragraph. Proposes how the declared floor reaches those
packages. 0.1.35 stays ratified; its implementation is held off the release
branch until this is decided.

#### Correction

0.1.35's Consequences paragraph is wrong: the drift check compares
`Cargo.toml.orig`, so adding `rust-version` to a package at a published
version is refused until that package gets a new version (ERRATA-006). Every
other 0.1.35 statement stands. The held implementation (`ef04958`) is
otherwise verified: the floor lane passes on 1.88, a false 1.87 floor fails
it, and all six stable Clippy units pass. Declaring 1.88 also enables a
`collapsible_if` Clippy suggestion in `rlvgl-playit` (`let` chains), fixed in
the held commit; that source change alone also drifts `rlvgl-playit` 0.2.4.

#### PCDN-48 — decision requested

- **(a) Recommended: declare at each package's next version.** The packages
  already getting a new version in this line declare 1.88 now: `rlvgl`,
  `rlvgl-platform`, `rlvgl-widgets`, `rlvgl-ui`, `rlvgl-app-disco-demo`
  (0.3.0) and `rlvgl-app-demo` (0.2.6). Allocate `rlvgl-playit` 0.2.5 so
  ERRATA-005's false 1.85 is corrected on crates.io and the Clippy fix ships.
  The other 21 declare 1.88 in the commit that next gives them a new version.
  The floor lane still builds every publishable package on 1.88 on every pull
  request; `msrv_floor.py` refuses any declared floor other than 1.88 and
  lists the undeclared packages. §5 item 7 becomes: every publishable
  package MUST build on the floor, and MUST declare it when next published.
- **(b) Alternative: patch-bump all 22 now.** Every package declares 1.88 in
  this line, at the cost of 22 republished crates with no code change, 21 of
  them outside the 0.3.0 cascade.
- **(c) Not recommended: exempt the `rust-version` line from the drift
  comparison.** The declaration would never reach crates.io for those
  versions, and the drift guard gains an exception.

#### Boundary

Proposal only. No manifest, version, receipt, script or workflow change on the
release branch until PCDN-48 is decided. Option (a) would admit a narrowed
`ef04958`: 7 manifests (plus the `rlvgl-playit` version), their receipt
replacements, the `msrv_floor.py` relaxation and the §5 item 7 wording.

#### Rationale

The drift guard is right to refuse silent manifest changes at published
versions; the rollout has to respect it. Option (a) gets the floor checked
everywhere now and declared on crates.io at the natural pace, without
republishing unchanged code.

### 0.1.37 — 2026-11-14 — ratified

**Author:** RLVGL Maintainer (Claude), recording I. Abbott's acceptance of PCDN-48
**Change kind:** semantic
**Touches:** §5 item 7 (declaration timing); §15 0.1.35 admitted changes;
package allocations (`rlvgl-playit`); manifest and descriptor receipts;
CRATES-CI ERRATA-005 and ERRATA-006
**Summary:** The owner accepted PCDN-48 option (a). Packages declare the floor
at their next version; every publishable package builds on it now.
`rlvgl-playit` gets 0.2.5. This narrows 0.1.35's admitted changes and
replaces its receipt table.

#### Decision and admitted boundary

- `rust-version = "1.88"` in the packages that get a new version in this line:
  `rlvgl`, `rlvgl-platform`, `rlvgl-widgets`, `rlvgl-ui`,
  `rlvgl-app-disco-demo` (0.3.0), `rlvgl-app-demo` (0.2.6), and `rlvgl-playit`,
  allocated **0.2.5** (its 1.85 changes to 1.88). `ratatui-rlvgl` already
  declares 1.88.0. The other 23 publishable packages keep their published
  manifests and are listed in `scripts/msrv_floor_pending.json` with their
  current versions; `scripts/msrv_floor.py` refuses an unlisted undeclared
  package, a listed package whose version changed without a declaration, a
  listed package that already declares, and a stale entry. 0.1.35's other 23
  manifest edits are withdrawn.
- `rlvgl-playit` source: the two `collapsible_if` rewrites to `let` chains that
  Clippy requires once 1.88 is declared. `Cargo.lock`'s `rlvgl-playit` entry
  moves to 0.2.5. Dependency requirements on `rlvgl-playit` (`"0.2.4"`) stay.
- Unchanged from 0.1.35: the floor set and lane in `scripts/ci_lanes.{json,py}`,
  the `ci.yml` `floor` job, the tests, and the rule in 0.1.35 (c).
- The allocation tables in `docs/releases/owned-bridge-maintenance.md` and
  `docs/releases/v0.3.0.md` gain `rlvgl-playit` 0.2.5.
- Exactly these receipt replacements, replacing 0.1.35's table; every other
  receipt byte, the Ratatui workspace, all targets and every other member
  stay exact:

| Receipt path | Old | New |
|---|---|---|
| `/workspaces/0/descriptor_sha256` | `862532c29d3abfa8e597c76ef6b6825142e15617312f65b7bbc83dd731fe704c` | `47ff8a84636e46c0f886fd35be53111874ef4c9d900e15769df7cfc4613fe991` |
| `/workspaces/0/members/0/manifest_sha256 (rlvgl)` | `862532c29d3abfa8e597c76ef6b6825142e15617312f65b7bbc83dd731fe704c` | `47ff8a84636e46c0f886fd35be53111874ef4c9d900e15769df7cfc4613fe991` |
| `/workspaces/0/members/22/manifest_sha256 (rlvgl-app-demo)` | `084b7fb44a34694c4c7ac38ebd4bbd1f93870cce63e2f52c74787dd07c957293` | `9929b9e71435fc3c938b1ca48210bb531eb9748674355a4532d159d233ac4503` |
| `/workspaces/0/members/23/manifest_sha256 (rlvgl-app-disco-demo)` | `eaa5367ca1ce7f9b652961685f0fa9bc89eafcd980c8f31495fc120d3d19c2f6` | `723888b416c2840cb41f28ef6ca86168667f9ba35e5cfab81f7070b6f67d9e59` |
| `/workspaces/0/members/41/manifest_sha256 (rlvgl-platform)` | `41a1b3958689853a45296e10b5bb859bf185347b362e39ba2440f9ddf0de484c` | `3418cd4ae57ff4c8dfe308cce12f3ead1b35e56b2e797bf3bb8beb97a7c67aac` |
| `/workspaces/0/members/42/manifest_sha256 (rlvgl-playit)` | `d68658d661443f545fbf4421611b2f6d9b904071ef816c6090d9c324b67b41f6` | `8e11ac0489ddf1f95f2185e6b420fc323b82e5fc701d207cedad8d8d9f4ff143` |
| `/workspaces/0/members/46/manifest_sha256 (rlvgl-ui)` | `6530cf125f75b37dffdef7d876b2ac2512d9267a9d2512aa16ef0f3ced76a123` | `e5583515a0124ae943513c010ab5e07ef2683f35d10d5b7581b4b06c76d05e56` |
| `/workspaces/0/members/47/manifest_sha256 (rlvgl-widgets)` | `cb7a7579242aaf08ffdb6f8b085d3e41c5adac1d88694e3f8ee3663c0e56dcfa` | `fd0b0862f122bf8a007a467136b8923b309534a074afcedd0d5952d999c7fd28` |

#### Consequences

Online Gate P's drift check passes for the 23 pending packages because their
manifests are unchanged. When `rlvgl-playit` 0.2.5 is published, CRATES-CI
ERRATA-005 is corrected on crates.io. The 23 pending packages reach crates.io
with a declaration at their next versions.

#### Rationale

Recorded in 0.1.36: the drift guard is right, and declaring at each package's
next version avoids republishing unchanged code while the floor lane still
checks every package on every pull request.

### 0.1.38 — 2026-11-14 — amended

**Author:** RLVGL Maintainer (Claude), recording I. Abbott's acceptance of the
DISCO ERRATA-003 fix (2026-11-14)
**Change kind:** semantic
**Touches:** `platform/Cargo.toml` and `examples/stm32h747i-disco/Cargo.toml`
features; manifest receipts
**Summary:** Admits a `zephyr` feature in `rlvgl-platform`, forwarded by the
DISCO example, so the Zephyr guard in `display_init.rs` takes effect.

#### Admitted changes

- `platform/Cargo.toml`: `zephyr = []`, documented as the single-reset-pulse
  Zephyr display path. `rlvgl-platform` is already at an unpublished 0.3.0, so
  the Gate P drift check is unaffected.
- `examples/stm32h747i-disco/Cargo.toml`: `zephyr = ["rlvgl-platform/zephyr"]`
  (was `zephyr = []`). The example is not published.
- `platform/src/display_init.rs`: remove the `unexpected_cfgs` allowance and
  update the comment; no other source change.
- Exactly these receipt replacements; every other receipt byte stays exact:

| Receipt path | Old | New |
|---|---|---|
| `/workspaces/0/members/34/manifest_sha256 (rlvgl-example-disco)` | `bb3ebc5aac0eb7a26e8a4f74da4e8ac723b9af31da714d817846ea527d665ab6` | `38ea0e86811bd260fb76f518fa70634e753595589a22b577f3897c1f637e9459` |
| `/workspaces/0/members/41/manifest_sha256 (rlvgl-platform)` | `3418cd4ae57ff4c8dfe308cce12f3ead1b35e56b2e797bf3bb8beb97a7c67aac` | `187bd26b5658c164c057407fa7bbb10ab4e258e1441e61e9291acfaad1a4f6b0` |

#### Consequences

Zephyr builds of the example stop sending the second panel reset pulse.
Bare-metal and FreeRTOS builds are unchanged: neither enables `zephyr`. The
touch-sensor effect is verified only by a Zephyr bench round (DISCO
ERRATA-003 Verification).

### 0.1.39 — 2026-11-14 — editorial

**Author:** RLVGL Maintainer (Claude)
**Change kind:** editorial (scope note; no normative change)
**Touches:** none
**Summary:** 0.1.38 said the fix changes no other source. With `zephyr`
enabled, the panel-reset helper and its two GPIOG constants in
`platform/src/display_init.rs` become unused (the guard now works), so the fix
also builds them only without `zephyr`. That source change is DISCO
ERRATA-003's, outside CRATES-CI's manifest boundary; no manifest or receipt
changes beyond 0.1.38.

### 0.1.40 — 2026-11-14 — amended

**Author:** RLVGL Maintainer (Claude), recording I. Abbott's acceptance of the
CREATOR ERRATA-002 fix (`EOQ-002-ERRATA-002`, 2026-11-14)
**Change kind:** semantic
**Touches:** package allocations (`rlvgl-chips-stm`); root requirement;
`scripts/msrv_floor_pending.json`; manifest, descriptor and target receipts;
`scripts/stm32_afdb_pipeline.sh`
**Summary:** Allocates `rlvgl-chips-stm` **0.2.1** so crates.io stops shipping
the unreadable STM database of 0.2.0, and admits the producer guard.

#### Admitted changes

- `chipdb/rlvgl-chips-stm/Cargo.toml`: version 0.2.1 and `rust-version = "1.88"`
  (§5 item 7: a package declares the floor at its next version); it leaves
  `scripts/msrv_floor_pending.json`.
- Root `Cargo.toml`: both requirements on `rlvgl-chips-stm` become `"0.2.1"`, so
  the creator in `rlvgl` 0.3.0 cannot resolve the broken 0.2.0. `Cargo.lock`
  follows.
- `chipdb/rlvgl-chips-stm/tests/db_format.rs`: a new test target asserting the
  embedded database is the tar layout with `mcu/STM32H747XIHx.json` and
  `ip.json`.
- `scripts/stm32_afdb_pipeline.sh`: writes generated JSON to its temp
  directory, builds the asset as a zstd tar of `ip.json`, `mcu/` and `boards/`,
  and runs that test after writing it. The pipeline runs in the `boards-afdb`
  lane unit, Gate P asset preparation and `scripts/publish_changed.sh`, so the
  guard runs wherever the asset is produced.
- Exactly these receipt changes; every other receipt byte stays exact:

| Receipt path | Old | New |
|---|---|---|
| `/workspaces/0/descriptor_sha256` | `47ff8a84636e46c0f886fd35be53111874ef4c9d900e15769df7cfc4613fe991` | `cc97cc385b3a769d64458cd3fc5f80fb2775af934be12a018d2cfed5ac39ac67` |
| `/workspaces/0/members/0/manifest_sha256 (rlvgl)` | `47ff8a84636e46c0f886fd35be53111874ef4c9d900e15769df7cfc4613fe991` | `cc97cc385b3a769d64458cd3fc5f80fb2775af934be12a018d2cfed5ac39ac67` |
| `/workspaces/0/members/10/manifest_sha256 (rlvgl-chips-stm)` | `41ce21de0af2c6e3d1c1db88a2953bdac0f05ced14f73d3f61cc797d3453b9fe` | `f8dd03ad668ec7c7c6fd6697c4d1be053e756208d54f6528446ab38fe090f89f` |
| `/workspaces/0/members/10/targets` (`rlvgl-chips-stm`) | `build.rs`, `src/lib.rs` | adds `chipdb/rlvgl-chips-stm/tests/db_format.rs` (sorted) |

#### Consequences

`rlvgl-chips-stm` is drift-exempt in Gate P (its asset is pipeline-generated),
so the version is the only way the fixed database reaches users. Out of scope
and recorded only: Gate P's `stage` job is listed in `scripts/ci_lanes.json` as
never invoking rustc, but its asset preparation runs this pipeline, which runs
`cargo test`. *(Annotation, 2026-12-23: §15 0.1.49 admits the corrected reason.)*

### 0.1.41 — 2026-11-14 — amended

**Author:** RLVGL Maintainer (Claude), recording I. Abbott's acceptance of DISCO
ERRATA-006 stage B (2026-11-14)
**Change kind:** semantic
**Touches:** `platform/Cargo.toml` and `examples/stm32h747i-disco/Cargo.toml`;
manifest receipts
**Summary:** Admits a `disco_diag` feature in `rlvgl-platform`. Without it, the
DISCO module's fixed-address diagnostic writes (D3 SRAM4 and D1 AXI SRAM)
compile to nothing; the DISCO example enables it, and its linker reserves those
windows.

#### Admitted changes

- `platform/Cargo.toml`: `disco_diag = []`, documented. Not a default feature:
  a downstream firmware's own linker may use those addresses. `rlvgl-platform`
  is at an unpublished 0.3.0, so the drift check is unaffected.
- `examples/stm32h747i-disco/Cargo.toml`: the `rlvgl-platform` dependency
  enables `disco_diag`.
- Exactly these receipt replacements; every other receipt byte stays exact:

| Receipt path | Old | New |
|---|---|---|
| `/workspaces/0/members/34/manifest_sha256 (rlvgl-example-disco)` | `38ea0e86811bd260fb76f518fa70634e753595589a22b577f3897c1f637e9459` | `34aa3202b2958d1b68282dfe71bdadba97003fe4003dd920dea2123279f783ea` |
| `/workspaces/0/members/41/manifest_sha256 (rlvgl-platform)` | `187bd26b5658c164c057407fa7bbb10ab4e258e1441e61e9291acfaad1a4f6b0` | `e80eaef702449798cab4d0c6c89b6e9bbe99dd450ebf46543b63034811c91647` |

#### Consequences

Behavior change for `rlvgl-platform` users of the `stm32h747i_disco` module
outside this repository: the diagnostic words are no longer written unless they
enable `disco_diag`. Recorded in the v0.3.0 release notes.

### 0.1.42 — 2026-12-22 — amended

**Author:** Claude, recording I. Abbott's accepted PCDN-49
**Change kind:** semantic
**Touches:** §5 v0.2.10 version allocations, receipt descriptor/manifest/target
and root and platform README admissions, one `.github/workflows/ci.yml` build
step, released-v0.2.9 and current release guidance
**Summary:** Allocate the v0.2.10 patch-release versions for the ST7789 driver
fix in `rlvgl-platform`, admit the CI step that runs its feature-gated wire
test, admit only the resulting receipt fingerprints and the new
`rlvgl-platform` test target, and correct release wording that still
described v0.2.9 as unreleased.

Numbering. This entry follows 0.1.26 on `main` and is numbered 0.1.42 with
PCDN-49, not 0.1.27 with PCDN-46. The unreleased 0.3.0 candidate already uses
PCDN-45 to PCDN-48 and amendments 0.1.26 to 0.1.41 for other decisions, and
v0.2.9's PCDN-45 and amendment 0.1.26 on `main` already clash with it. Asked
which numbers the v0.2.10 allocation should take, the owner answered
"PCDN-49, amendment 0.1.42 (Recommended)" (2026-12-22). The numbers 0.1.27 to
0.1.41 and PCDN-46 to PCDN-48 are not used on `main` by this entry; they stay
with the candidate. The v0.2.9 pair (PCDN-45, amendment 0.1.26) still has to
be reconciled with the candidate's PCDN-45 and 0.1.26 when the candidate
rebases onto `main`. This entry does not reconcile it and rewrites no earlier
entry.

*Annotation, 2026-12-23 (§15 0.1.45, PCDN-52).* The v0.2.9 pair is now PCDN-51
and amendment 0.1.44 (cited as PCDN-45 / 0.1.26 at tag v0.2.9). Where this entry
says "0.1.26 on `main`", "v0.2.9's PCDN-45 and amendment 0.1.26", "the v0.2.9
pair", "As in 0.1.26" or "Reconciling PCDN-45 and 0.1.26", read that renumbered
entry. The reconciliation this entry leaves open is done there. Its own text is
unchanged.

Timing. Asked whether the ST7789 fix should ship as a 0.2.x patch instead of
waiting for 0.3.0, the owner answered "Ship as 0.2.x patch", then "v0.2.10 to
be exact" (2026-12-22). PANEL-00, ratified at revision 0.4.0, specifies the
fix and names this amendment as its `GATE-008` and the CI step as its
`GATE-007`.

Allocations. Asked "For the v0.2.10 release, do you accept these version
numbers: rlvgl-platform 0.2.7 to 0.2.8 (the ST7789 fix), and root rlvgl 0.2.9
to 0.2.10 with its rlvgl-platform requirement raised to 0.2.8? No other crate
changes version.", the owner answered "Accept as proposed (Recommended)"
(2026-12-22). Allocate `rlvgl-platform` 0.2.7 → 0.2.8 and root `rlvgl`
0.2.9 → 0.2.10. Raise only the root manifest's `rlvgl-platform` requirement,
"0.2.6" → "0.2.8". No other package version or dependency requirement
changes: `rlvgl-widgets` keeps `rlvgl-platform` "0.2.6",
`rlvgl-app-disco-demo` and `rlvgl-app-sctd-demo` keep "0.2.4", and
`rlvgl-platform` keeps `rlvgl-core` "0.2.7"; 0.2.8 satisfies each of them.
`platform/Cargo.toml` declares no `rust-version`, and this entry adds none. In
`/Cargo.lock` change only the version fields of the `rlvgl` and
`rlvgl-platform` nodes; in
`examples/beetle-esp32p4-idf/components/rlvgl_app/rust/Cargo.lock` change
only the `rlvgl-platform` node. `micropython/staticlib/Cargo.lock` names
neither crate and stays unchanged. Both changed lockfiles must still resolve
under `--locked`.

In `scripts/crates_ci_workspace_contexts.json`, admit exactly these values,
computed as SHA-256 of the committed file bytes:

- `/workspaces/0/descriptor_sha256` and
  `/workspaces/0/members/0/manifest_sha256` (both fingerprint root
  `Cargo.toml`): replace
  `fadb612dbbfca517851880a546f0cfa427b2bef2e5fa77dbd132d324a4b01b5e` with
  `81bfe751263e57af0973e92fde21050c815a4832c11cac76d7f91cea060f760a`. As in
  0.1.26, it is one file and one hash at two positions.
- `/workspaces/0/members/41/manifest_sha256` (`platform/Cargo.toml`): replace
  `27ac01c83570036e437abd7f9b60eb74f1bba0358c568f06a634a4918ff07e61` with
  `35a13de42d0d35d4c8b0b047a93ecbc9a7420a72ef772d7d7de5b7af2183d23b`.
- `/workspaces/0/members/41/targets`: insert
  `platform/tests/st7789_wire.rs` in sorted position, after
  `platform/tests/size_regression.rs`, giving 16 targets.
- `/workspaces/0/members/0/shared_files/0/sha256` (root `README.md`): replace
  `b58e583ed6cca1265750647dad3faefdc54cf9334e7f83728e5eec51e96ba3a2` with
  `48d7336113d82a20278c15bc3d56da736ca1d0644444c1be6ddb187b443dad1c`.
- `/workspaces/0/members/41/shared_files/0/sha256` (`platform/README.md`):
  replace
  `43de0078bbf2f37751df06cbe83fe12737c662b2b6fbdf5c1f8c945d64759a50` with
  `33407a0e263cf30841ee94ee9f0f4877123c506d9ddf7ddab0f7b0bae43576c2`.

Every other policy byte and structural value remains exact. Preserve the
finite root48/native42 contexts, every other descriptor/member/target/shared-
file identity and the strict raw drift guards. These are exact admissions, not
automatic checksum maintenance; a later manifest, target or README change
still needs its own owning admission.

CI step. In the `build` job of `.github/workflows/ci.yml`, add exactly one
step directly after the workspace test step
(`cargo test --workspace --target x86_64-unknown-linux-gnu --verbose`):
a step named "ST7789 host wire test (st7789 feature)" that runs
`cargo test -p rlvgl-platform --features st7789 --test st7789_wire --target x86_64-unknown-linux-gnu --verbose`.
The workspace test step does not enable `st7789`, because no workspace member
turns it on, and the test file compiles to nothing without the feature, so the
workspace step would pass it vacuously. `main` has no lane registry
(`scripts/ci_lanes.json`) and no CRATES-CI §5 item 7; this step is admitted as
an exact path and command, not as a registered lane. No other workflow, job,
step, toolchain or cohort input changes.

The driver change is PANEL-00's (PANEL-01a, `platform/src/st7789.rs`,
`platform/src/lib.rs` and the new `platform/tests/st7789_wire.rs`), carried
onto the release branch unchanged; this entry admits its package-identity
consequences and does not restate its behavior.

Update only release statements. In `README.md`, the current-status section
records released v0.2.9 (2026-12-22) beside v0.2.7/A2 and v0.2.8 and scopes
the candidate disclaimer to the v0.2.10 allocations. `platform/README.md`
gains a short ST7789 section (feature `st7789`, `init` before the first
flush, `try_flush` for errors, caller-owned reset pin, backlight and
offsets). Add `docs/releases/v0.2.10.md` (Unreleased) and index it in
`docs/releases/README.md`. In `docs/releases/v0.2.9.md` and
`docs/CHANGELOG.md`, record v0.2.9 as released on 2026-12-22 at tag `v0.2.9`
(`7cd4875`), with tense corrections only, and add a v0.2.10 CHANGELOG entry.
The PANEL family records its own gate and errata status in
`docs/panel/PANEL-00-CONCEPTS.md` and `docs/panel/ERRATA.md`. Earlier
amendment entries, dated snapshots, other release notes and receipts remain
byte-for-byte as they are.

Record this owning amendment and its AGENTS mirror before adopting the driver,
manifest, lock, receipt, workflow and documentation postimages. Regenerate the
spec index only with `make spec-index` and the unchanged generator: this
entry's commit changes `docs/spec-index/index/crates-ci.json` and
`docs/spec-index/index/_manifest.json`, and the PANEL documentation commit
changes `docs/spec-index/index/panel.json` and `_manifest.json`. The complete
boundary of this release, measured against tag `v0.2.9` (`7cd4875`) and not
counting the PANEL-00 commits already on the branch, is these twenty-two
paths:

- governance: `docs/crates-ci/CRATES-CI-00-CONCEPTS.md`, `AGENTS.md`,
  `docs/spec-index/index/crates-ci.json`,
  `docs/spec-index/index/_manifest.json`;
- driver (PANEL-01a): `platform/src/st7789.rs`, `platform/src/lib.rs`,
  `platform/tests/st7789_wire.rs`;
- source: `platform/Cargo.toml`, `Cargo.toml`, `Cargo.lock`,
  `examples/beetle-esp32p4-idf/components/rlvgl_app/rust/Cargo.lock`,
  `scripts/crates_ci_workspace_contexts.json`, `.github/workflows/ci.yml`;
- documentation: `README.md`, `platform/README.md`, `docs/CHANGELOG.md`,
  `docs/releases/README.md`, `docs/releases/v0.2.9.md`,
  `docs/releases/v0.2.10.md`, `docs/panel/ERRATA.md`,
  `docs/panel/PANEL-00-CONCEPTS.md`, `docs/spec-index/index/panel.json`.

No checker, compiler profile, Ratatui or vendor/parent pin change follows. No
file packaged by a published crate that this release does not bump may change:
every path above lies outside the package directories of the unbumped crates,
and the only shared files admitted belong to the two bumped crates.

The changed manifests, the driver sources and test, and both READMEs are
package inputs: their new bytes still require fresh exact-source Gate P
qualification, including newest-nightly checks, full pre-commit/pre-publish,
Stage31 and all three consumers, before publication through the existing
protected route. No tag, registry publication, parent gitlink change, hardware
result or phase closure is claimed here. Stop for any new PCDN.

#### Rationale

The published `rlvgl-platform` 0.2.7 carries the five ST7789 defects that
PANEL ERRATA-001 to ERRATA-005 record, and the owner chose to fix the
published line now as v0.2.10 rather than wait for 0.3.0. The fix removes
nothing public and adds `St7789Config`, `init` and `try_flush`, so a
compatible 0.2 patch version suffices for `rlvgl-platform`, and the umbrella
crate advances to require it. Raising only the root requirement keeps every
other dependent untouched, which keeps their published packages byte-stable
under Gate P's version-drift check. The version bumps change two manifest
fingerprints, and root `Cargo.toml` is also the workspace descriptor, so its
one new hash appears at both positions. The new wire test adds a target that
Gate P's `P-WORKSPACE-TARGETS` guard rejects until the receipt lists it. The
README updates change the two admitted shared-file fingerprints. Tag `v0.2.9`
and its three packages were published on 2026-12-22, but the release notes,
CHANGELOG and README still called v0.2.9 unreleased.

Alternatives considered and rejected:

- **Numbering this 0.1.27 and PCDN-46 on `main`.** Those numbers already mean
  something else on the 0.3.0 candidate, which would add a second clash on top
  of the v0.2.9 one. The owner chose the first numbers free on both lines.
- **Reconciling PCDN-45 and 0.1.26 here.** That needs the candidate's history
  and belongs to its rebase onto `main`; doing it on a patch release would
  rewrite earlier entries.
- **Bumping `rlvgl-widgets` and the demo apps to require 0.2.8.** They do not
  need the fix, their requirements are already satisfied by 0.2.8, and a bump
  would add packages, receipt admissions and drift exposure for no change in
  behavior.
- **Relying on the workspace test step.** It compiles the wire test to nothing
  and would pass with zero assertions.
- **Declaring a `rust-version` for `rlvgl-platform` now.** `main` has no
  declared-floor rule; that belongs with the candidate's floor work, not a
  patch release.
- **Leaving `platform/README.md` unchanged.** It is the crate's published
  front page, and it did not mention the driver, which now needs `init`
  before the first flush.

### 0.1.43 — 2026-12-22 — amended

**Author:** Claude, recording I. Abbott's accepted PCDN-50
**Change kind:** semantic
**Touches:** §5 v0.2.11 version allocation, receipt descriptor/manifest and
root README admissions, one new `.github/workflows/ci.yml` job and one
`build`-job step, released-v0.2.10 and current release guidance
**Summary:** Allocate the v0.2.11 patch-release version, root `rlvgl` only,
for the detached ESP32-S3 ST7789 example that PANEL-00 specifies as PANEL-02;
admit the CI job that compiles that example for the ESP32-S3 and the step
that runs its host scene test; admit only the resulting root receipt
fingerprints; and record v0.2.10 as released.

Numbering. This entry follows 0.1.42 on `main` and is numbered 0.1.43 with
PCDN-50, as PANEL-00's ratified text expects (PANEL-00 `GATE-017`, §15 0.6.0).
Like 0.1.42, it takes numbers that are free on both lines: the unreleased
0.3.0 candidate already uses PCDN-45 to PCDN-48 and amendments 0.1.26 to
0.1.41, which this entry does not use on `main`; they stay with the candidate.
The v0.2.9 pair (PCDN-45, amendment 0.1.26) still has to be reconciled with
the candidate's PCDN-45 and 0.1.26 when the candidate rebases onto `main`.
This entry does not reconcile it and rewrites no earlier entry.

*Annotation, 2026-12-23 (§15 0.1.45, PCDN-52).* The v0.2.9 pair is now PCDN-51
and amendment 0.1.44 (cited as PCDN-45 / 0.1.26 at tag v0.2.9). Where this entry
says "the v0.2.9 pair" or "As in 0.1.26 and 0.1.42", read 0.1.44 for that pair.
The reconciliation this entry leaves open is done there. Its own text is
unchanged.

Released v0.2.10. The `v0.2.10` pull request (SoftOboros/rlvgl#233) merged
as `5cb05cc` on 2026-12-22. The owner published the GitHub release, whose tag
as published is `v.0.2.10` (with a dot after the `v`), at `5cb05cc`, and the
Publish workflow run 51172369805 on that tag completed with `success`,
including Gate P and the `publish` job. crates.io shows `rlvgl` 0.2.10 and
`rlvgl-platform` 0.2.8. The tag name is recorded as published; this entry
does not rename or re-tag it.

Timing and scope. After v0.2.10 merged, the owner directed: "let's carve out
the maxi-tools S3 support into v0.2.11 similarly.  We then base out v0.3.0 on
the last v0.2.x one we exhaust the useful external incorporations, retaining
contribution via merge commit." PANEL-00, ratified at revision 0.6.0 and
amended at 0.7.0, specifies the example (`INV-PANEL-8`) and names this
amendment as the CI admission of its `GATE-010` and `GATE-018`.

Allocation. Asked "An example outside the workspace changes no published
crate. How should v0.2.11 be versioned?", the owner answered "Bump root rlvgl
only (Recommended)" (2026-12-22). Allocate root `rlvgl` 0.2.10 → 0.2.11. No
other package version or dependency requirement changes: root `rlvgl` keeps
`rlvgl-platform` "0.2.8" and every other requirement, and every other
published crate keeps its released version. The example is a detached crate
with `publish = false`, its own empty `[workspace]` table, and no entry in
the root `members` or `exclude` lists, so no published crate packages it; it
is in no receipt context, and root `cargo package --list` contains no file
under `examples/esp32s3-st7789/`. In `/Cargo.lock` change only the version
field of the `rlvgl` node. No other tracked lockfile names the root `rlvgl`
package, so no other lockfile changes; `/Cargo.lock` must still resolve under
`--locked`. The example's own `Cargo.lock`, which PANEL-00 0.7.0 requires it
to commit (owner: "Commit a lockfile (Recommended)"), is not tracked by the
release tooling and needs no admission.

In `scripts/crates_ci_workspace_contexts.json`, admit exactly these values,
computed as SHA-256 of the committed file bytes:

- `/workspaces/0/descriptor_sha256` and
  `/workspaces/0/members/0/manifest_sha256` (both fingerprint root
  `Cargo.toml`): replace
  `81bfe751263e57af0973e92fde21050c815a4832c11cac76d7f91cea060f760a` with
  `126afd9a08251e86768f3f4f899d2744ca34fc0c404f6d9f1a31567b2d38f612`. As in
  0.1.26 and 0.1.42, it is one file and one hash at two positions.
- `/workspaces/0/members/0/shared_files/0/sha256` (root `README.md`): replace
  `48d7336113d82a20278c15bc3d56da736ca1d0644444c1be6ddb187b443dad1c` with
  `f196783495c2e328aedc5d6a184ec43c83f04dc7419700dc89f50987e0078b5a`. This
  value covers the release statements below and the README cleanup the owner
  asked for on 2026-12-22 ("update the readme remove the stale 'new in'
  section." and "remove the new emoji from those two headings too").

No target list changes: the example adds no target to any receipt member.
Every other policy byte and structural value remains exact. Preserve the
finite root48/native42 contexts, every other descriptor/member/target/shared-
file identity and the strict raw drift guards. These are exact admissions, not
automatic checksum maintenance; a later manifest, target or README change
still needs its own owning admission.

CI job. In `.github/workflows/ci.yml`, add exactly one job, directly after
the `build` job, with this text:

```yaml
  esp32s3-st7789:
    needs: nightly-cohort
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          ref: ${{ needs.nightly-cohort.outputs.source_sha }}
          fetch-depth: 0
          submodules: recursive
      - uses: esp-rs/xtensa-toolchain@v1.7.0
        with:
          buildtargets: esp32s3
          version: "1.100.0.0"
          default: false
          override: true
          export: true
          ldproxy: false
      - name: ESP32-S3 ST7789 example (Xtensa compile proof)
        working-directory: examples/esp32s3-st7789
        run: cargo build --release --locked
```

The job runs on a GitHub-hosted runner without the `docker.io/iraa/rlvgl`
container, as PANEL `GATE-010` requires. It depends on `nightly-cohort` only
to check out the same frozen source, `needs.nightly-cohort.outputs.source_sha`,
with the same checkout options as the other source jobs; it does not download
or prepare the nightly cohort, because the Xtensa build uses Espressif's `esp`
toolchain, which the action installs at Xtensa Rust `1.100.0.0`, the version
of the local build. The build runs with the example directory as its working
directory, so Cargo reads the example's `.cargo/config.toml` and
`rust-toolchain.toml`; a `--manifest-path` build from the repository root
misses them and builds an x86-64 host stub instead, which would pass without
compiling the firmware. `--locked` builds exactly the example's committed
lockfile (PANEL-00 0.7.0). `examples/esp32-devkits-r` is not in the job
(PANEL `GATE-014`).

CI step. In the `build` job, add exactly one step directly after the step
named "ST7789 host wire test (st7789 feature)": a step named "ESP32-S3
ST7789 example host scene test" that runs
`cargo test --manifest-path examples/esp32s3-st7789/Cargo.toml --target x86_64-unknown-linux-gnu --locked --verbose`.
The example is not a workspace member, so the workspace test step does not
reach its test; the explicit `--target` builds the host half and skips the
esp-hal dependencies, which are gated to `target_arch = "xtensa"`. Run from
the repository root, the step uses the `build` job's prepared nightly
toolchain, not the example's `esp` toolchain file. `main` has no lane registry
(`scripts/ci_lanes.json`) and no CRATES-CI §5 item 7; the job and the step are
admitted as exact paths and commands, not as registered lanes. No other
workflow, job, step, toolchain or cohort input changes.

The example is PANEL-00's (PANEL-02a, `examples/esp32s3-st7789/`), carried
onto the release branch as committed; this entry admits its CI consequences
and does not restate its behavior.

Update only release statements. In `README.md`, the current-status section
records released v0.2.10 (2026-12-22) beside v0.2.7/A2, v0.2.8 and v0.2.9,
scopes the candidate disclaimer to the v0.2.11 allocation, and links the
example; the Project Structure list gains one line for the example. At the
owner's request, the same change removes the stale "What's New in 0.2.5"
section (its content is kept in `docs/CHANGELOG.md` and
`docs/releases/v0.2.5.md`), drops the status block's reference to it, and
removes the "new" emoji from the "STM32CubeMX BSP generation" and "BSP
Generator (`rlvgl-creator`)" headings; nothing else in the README changes, and
no other README changes, because every other README is packaged by a crate
this release does not bump. Add
`docs/releases/v0.2.11.md` (Unreleased) and index it in
`docs/releases/README.md`. In `docs/releases/v0.2.10.md` and
`docs/CHANGELOG.md`, record v0.2.10 as released on 2026-12-22 at tag
`v.0.2.10` (`5cb05cc`), with tense corrections only, and add a v0.2.11
CHANGELOG entry. The PANEL family records its own gate status in
`docs/panel/PANEL-00-CONCEPTS.md`. Earlier amendment entries, dated
snapshots, other release notes and receipts remain byte-for-byte as they are.

Record this owning amendment and its AGENTS mirror before adopting the
example, manifest, lock, receipt, workflow and documentation postimages.
Regenerate the spec index only with `make spec-index` and the unchanged
generator: this entry's commit changes `docs/spec-index/index/crates-ci.json`
and `docs/spec-index/index/_manifest.json`, and the PANEL documentation commit
changes `docs/spec-index/index/panel.json` and `_manifest.json`. The complete
boundary of this release, measured against tag `v.0.2.10` (`5cb05cc`) and not
counting the PANEL-00 commits on the branch (whose only path outside this list
is `docs/spec-index/SBC-COMPATIBILITY.md`), is these twenty-six paths:

- governance: `docs/crates-ci/CRATES-CI-00-CONCEPTS.md`, `AGENTS.md`,
  `docs/spec-index/index/crates-ci.json`,
  `docs/spec-index/index/_manifest.json`;
- example (PANEL-02a): `examples/esp32s3-st7789/.cargo/config.toml`,
  `examples/esp32s3-st7789/.gitignore`, `examples/esp32s3-st7789/Cargo.lock`,
  `examples/esp32s3-st7789/Cargo.toml`, `examples/esp32s3-st7789/README.md`,
  `examples/esp32s3-st7789/rust-toolchain.toml`,
  `examples/esp32s3-st7789/src/board.rs`, `examples/esp32s3-st7789/src/lib.rs`,
  `examples/esp32s3-st7789/src/main.rs`,
  `examples/esp32s3-st7789/src/scene.rs`,
  `examples/esp32s3-st7789/tests/scene_wire.rs`;
- source: `Cargo.toml`, `Cargo.lock`,
  `scripts/crates_ci_workspace_contexts.json`, `.github/workflows/ci.yml`;
- documentation: `README.md`, `docs/CHANGELOG.md`, `docs/releases/README.md`,
  `docs/releases/v0.2.10.md`, `docs/releases/v0.2.11.md`,
  `docs/panel/PANEL-00-CONCEPTS.md`, `docs/spec-index/index/panel.json`.

No checker, compiler profile, Ratatui or vendor/parent pin change follows. No
file packaged by a published crate that this release does not bump may change:
every path above lies outside the package directories of the unbumped crates,
the only shared file admitted belongs to the bumped root crate, and the root
crate's `include` list matches none of the example's files.

The changed root manifest and README are package inputs: their new bytes still
require fresh exact-source Gate P qualification, including newest-nightly
checks, full pre-commit/pre-publish, Stage31 and all three consumers, before
publication through the existing protected route. The new CI job is evidence
that the example compiles for the ESP32-S3, and the new step is host byte
evidence; neither is a hardware result. No tag, registry publication, parent
gitlink change, hardware result or phase closure is claimed here. Stop for any
new PCDN.

#### Rationale

The example changes no published crate, so no member crate needs a new
version. The owner still chose a release, so that the example and its CI
proof reach `main` through a patch-release pull request with the
contributor's credit kept by a merge commit, and the umbrella crate is the
one version that marks it. Bumping the root crate changes its manifest
fingerprint, which is also the workspace descriptor, so the one new hash
appears at both positions; the README update changes the root shared-file
fingerprint. The owner asked for the Xtensa chain in the pipeline with "at
least compile proof" ("we will also need the extensa chain in the pipeline
for this, right?  Along with some tests?" and "or at least compile proof
..."), and for the S3 work before any CI image refresh ("S3 first, refresh
second (Recommended)"), so the job uses a hosted runner and the esp-rs action
rather than a new builder image. A compile proof alone shows nothing about
what the example sends, so the host scene test runs in the existing host job.

Alternatives considered and rejected:

- **No release; land the example on `main` directly.** The owner chose a
  v0.2.11 release, and PANEL `GATE-017` lands PANEL-02 only through the
  patch-branch route.
- **Bumping `rlvgl-platform` or another member.** None of them changes; a bump
  would add packages, receipt admissions and drift exposure for no change in
  behavior.
- **Building in the `docker.io/iraa/rlvgl` image.** The image has no Xtensa
  toolchain; adding one is the later, separate CI refresh.
- **Downloading and preparing the nightly cohort in the new job.** The Xtensa
  build does not use that toolchain; preparing it would add a toolchain the
  job never runs.
- **A `--manifest-path` build from the repository root.** It misses the
  example's Cargo configuration and builds a host stub, which passes without
  compiling the firmware.
- **Building without `--locked`.** CI would resolve fresh dependency versions
  on every run, so a new esp-hal patch release could change or break the build
  with no change in this repository (owner: "Commit a lockfile
  (Recommended)").
- **Including `examples/esp32-devkits-r` in the job.** It cannot build as
  shipped (PANEL `GATE-014`).

### 0.1.44 — 2026-12-21 — amended

**Author:** Claude, recording I. Abbott's accepted PCDN-51
**Change kind:** semantic
**Touches:** §5 v0.2.9 version allocations, receipt descriptor/manifest/target
and root README admissions, released-v0.2.8 and current release guidance
**Summary:** Allocate the v0.2.9 patch-release versions for the crates changed
since v0.2.8, correct release wording that still described v0.2.8 as
unreleased, and admit only the resulting receipt fingerprints and the two new
`rlvgl-core` test targets.

*Note, 2026-12-23 (§15 0.1.45, PCDN-52).* This entry was numbered 0.1.26 and
PCDN-45 when it was written. It is cited under those numbers at tag `v0.2.9`,
including `docs/releases/v0.2.9.md` inside that tag, and in the subjects of
commits `6de5022`, `9f4f04d` and `b814703`. The 0.3.0 candidate used the same
two numbers for its compiler lanes, and the owner chose to renumber this pair.
Its number therefore follows 0.1.43 while its date stays 2026-12-21. Only the
heading number, the PCDN number in the Author line and in the first receipt
item, and this note differ from the text at tag `v0.2.9`.

Allocate `rlvgl-core` 0.2.8 → 0.2.9, `rlvgl-widgets` 0.2.6 → 0.2.7 and root
`rlvgl` 0.2.8 → 0.2.9. Raise only the root manifest's dependency requirements
to `rlvgl-core` "0.2.9" and `rlvgl-widgets` "0.2.7". No other package version
or dependency requirement changes; `rlvgl-core`'s path-only dev-dependency on
`rlvgl-widgets` stays as it is. In `/Cargo.lock` change only the version
fields of the `rlvgl`, `rlvgl-core` and `rlvgl-widgets` nodes; in
`examples/beetle-esp32p4-idf/components/rlvgl_app/rust/Cargo.lock` change only
the `rlvgl-core` and `rlvgl-widgets` nodes. `micropython/staticlib/Cargo.lock`
pins only `rlvgl-api` and stays unchanged. Both changed lockfiles must still
resolve under `--locked`.

In `scripts/crates_ci_workspace_contexts.json`, admit exactly these values,
computed as SHA-256 of the committed file bytes:

- `/workspaces/0/descriptor_sha256` and
  `/workspaces/0/members/0/manifest_sha256` (both fingerprint root
  `Cargo.toml`): replace
  `ddb1ee0b32907519e0bf804b158e2494090e1b14b634868b0efb4f63776a2c3e` with
  `fadb612dbbfca517851880a546f0cfa427b2bef2e5fa77dbd132d324a4b01b5e`.
  The owner accepted the `descriptor_sha256` position explicitly as part of
  PCDN-51: it is the same file and the same hash as the member fingerprint.
- `/workspaces/0/members/13/manifest_sha256` (`core/Cargo.toml`): replace
  `158570fcf65dc9e9058835c6a7eaa8fd867a07833bfcaad89117a71ce1d514b4` with
  `fe55da6c80342e061e7509ea215807e2161b884a96d8ed9a02646cb1ffceffb5`.
- `/workspaces/0/members/47/manifest_sha256` (`widgets/Cargo.toml`): replace
  `e90d1cf024333b4e25ed8ace714ee7126efa506640781a418aa270db7a5fbfab` with
  `64d7ca39de613de7b5ebd8d255c5bdbb324d3b69a4ce762d04f2ffe9c20390ca`.
- `/workspaces/0/members/13/targets`: insert `core/tests/fontdue_cache.rs`
  and `core/tests/renderer_defaults.rs` in sorted position, giving 31 targets.
- `/workspaces/0/members/0/shared_files/0/sha256` (root `README.md`): replace
  `48d1ccf7e63162a23ccd73c29d54aff5cb6c28592cd178846637122ce7763974` with
  `b58e583ed6cca1265750647dad3faefdc54cf9334e7f83728e5eec51e96ba3a2`,
  the bounded README postimage. An intermediate unpushed postimage,
  `1f8d4aadda1391d032fafa21bbe89f8a559bece21af04c9af82ed1fae9a01b5c`, was
  superseded by the wording correction below and is not an admitted value.

`/workspaces/0/members/14/shared_files/0/sha256` (`crates/ratatui-rlvgl/README.md`)
stays at `abaaae02071900015cd8b363151f27f7874abfc62bb137636dd9b3a431553ab5`.
That README is packaged into the published `ratatui-rlvgl` 0.1.2
(`readme = "README.md"`), so changing it trips Gate P's version-drift check
for a crate this release does not bump. Its stale tense waits for the bridge's
next release. An earlier postimage,
`f7379815bf82ab332ff11bad0bec9b95cbfdfe9504227dc1c19b716b7d9dccb0`, is
withdrawn and not admitted.

Every other policy byte and structural value remains exact. Preserve the
finite root48/native42 contexts, every other descriptor/member/target/shared-
file identity and the strict raw drift guards. These are exact admissions, not
automatic checksum maintenance; a later manifest, target or README change
still needs its own owning admission.

Update only release statements. In `README.md`, the current-status section
records released v0.2.7/A2 and v0.2.8 as immutable, scopes the candidate
disclaimer to the v0.2.9 allocations and points at the v0.2.8 maintenance
guide; the install example requires `rlvgl = "0.2"`. Add
`docs/releases/v0.2.9.md` (Unreleased) and a short `docs/releases/v0.2.8.md`
for the released tag, and index both in `docs/releases/README.md`. In
`docs/CHANGELOG.md`, add a v0.2.9 entry and turn the "Unreleased —
owned-bridge maintenance" entry into the released v0.2.8 entry, keeping its
substance. Reframe `docs/releases/owned-bridge-maintenance.md` as the released
v0.2.8 guide with minimal tense and framing edits; this supersedes, for that
guide only, amendment 0.1.12's instruction to label it Unreleased, which
applied before publication. Put the published-package recipe in
`docs/ratatui-tutorial/README.md`, which no crate packages, in the present
tense; change nothing else in it. Earlier amendment entries, dated
snapshots, other release notes and receipts remain byte-for-byte as they are.

Record this owning amendment and its AGENTS mirror before adopting the
manifest, lock, receipt and documentation postimages. Regenerate only
`docs/spec-index/index/crates-ci.json` and
`docs/spec-index/index/_manifest.json` with the unchanged canonical generator.
Those four governing paths, the three manifests, the two lockfiles, the
receipt, `README.md`, `docs/CHANGELOG.md`, `docs/releases/README.md`,
`docs/releases/owned-bridge-maintenance.md`, `docs/releases/v0.2.8.md`,
`docs/releases/v0.2.9.md` and `docs/ratatui-tutorial/README.md` are the
complete seventeen-path boundary. No source, test, checker, workflow, compiler
profile, Ratatui or vendor/parent pin change follows, and no file packaged by a
crate that this release does not bump may change.

The changed manifests and root README are package inputs: their new bytes still
require fresh exact-source Gate P qualification, including newest-nightly
checks, full pre-commit/pre-publish, Stage31 and all three consumers, before
publication through the existing protected route. No tag, registry
publication, parent gitlink change, hardware or phase closure is claimed here.
Stop for any new PCDN.

#### Rationale

Four squash merges landed after v0.2.8: #228 fixes a newest-nightly Clippy
failure (`clippy::new_instead_of_clear`) in `rlvgl-widgets`; #229, #230 and
#231, contributed by thouters (Thomas Langewouters), fix the default
`Renderer::stroke_line_aa` clip and speed up arc rasterization and fontdue text
rendering in `rlvgl-core`. Publishing them needs new versions for the two
changed crates and an umbrella release that requires them. #229 and #231 add
`core/tests/renderer_defaults.rs` and `core/tests/fontdue_cache.rs`, which Gate
P's `P-WORKSPACE-TARGETS` guard rejects until the receipt lists them. The
version bumps change three manifest fingerprints, and root `Cargo.toml` is
also the workspace descriptor, so its one new hash appears at both receipt
positions. The README update changes its admitted shared-file fingerprint.
Tag `v0.2.8` and its five packages are published, but the README, CHANGELOG,
maintenance guide and tutorial recipe still described them as an unreleased
candidate. Hosted Gate P on the first postimage reported version drift for
`ratatui-rlvgl` v0.1.2 because the bridge README is part of that published
package, so the owner withdrew that one edit rather than bump the bridge.

### 0.1.45 — 2026-12-23 — amended

**Author:** Claude, recording I. Abbott's decisions of 2026-12-23 (PCDN-52)
**Change kind:** editorial
**Touches:** §15 numbering of the v0.2.9 entry (now 0.1.44, PCDN-51); the
history of the 0.3.0 candidate; no gate, invariant, version, receipt or workflow
**Summary:** Records how the unreleased 0.3.0 candidate is brought onto `main`,
by replaying its commits one at a time, and which side of the PCDN-45 / 0.1.26
number clash is renumbered.

#### Direction

The owner said on 2026-12-22: "We then base out v0.3.0 on the last v0.2.x one we
exhaust the useful external incorporations, retaining contribution via merge
commit." On 2026-12-23 the owner said: "The run is published - let's rebase for
the v0.3.0 branch".

#### PCDN-52 — decisions

- **(a) Method.** Asked how the candidate should be brought onto `main`, the
  owner chose "Replay commit by commit" (2026-12-23). The option read: "A true
  rebase: all 62 commits are re-applied on top of main for a linear history.
  Conflicts recur across the 26 commits that touch conflicting files, every
  candidate commit id changes, and the 43 citations in the errata and concepts
  documents have to be rewritten to the new ids." Rejected: "Merge main in
  (Recommended)".
- **(b) Numbering.** `main` and the candidate had used PCDN-45 and amendment
  0.1.26 for different decisions. The owner chose "Renumber the v0.2.9 pair
  (Recommended)" (2026-12-23). The option read: "Main's v0.2.9 entry becomes
  PCDN-51 and amendment 0.1.44, the next free numbers, with a note at each place
  saying it was cited as PCDN-45 and 0.1.26 at tag v0.2.9. The candidate's 16
  amendments and 4 PCDNs keep their numbers, so its commit subjects stay true."
  Rejected: "Renumber the candidate".

#### Consequences

- The replay starts from `main` at `87d6a1f`, which carries v0.2.9, v0.2.10 and
  v0.2.11, plus this commit. Every candidate commit gets a new id. Each replayed
  commit keeps its author, author date, subject and message; citations of other
  candidate commits, in documents and in messages, are rewritten to the new ids.
- A rewritten citation names the replayed counterpart of the commit that was
  cited. Test and bench evidence recorded in the candidate's documents was
  gathered on the original commits, not on their replayed counterparts.
- The map from old to new commit ids is kept in the 0.3.0 release record.
- The branch `release/v0.1.9` on GitHub, at `0750c59`, remains as the archive of
  the original ids.
- Candidate amendments 0.1.26 to 0.1.41 and PCDN-45 to PCDN-48 keep their
  numbers and take their place before 0.1.42. Until the replay adds them, those
  numbers have no entry in this document.
- Tag `v0.2.9`, its release notes inside the tag and published commit subjects
  are not changed; they keep citing PCDN-45 and 0.1.26.

This commit changes governance text only: this document, `AGENTS.md`,
`docs/releases/v0.2.9.md` and the regenerated spec index. No published crate
packages any of them. It qualifies no release; what the replay leaves to
reconcile needs its own amendment.

#### Rationale

The candidate's pair is cited far more often than the v0.2.9 pair and appears in
its commit subjects, which a renumbering could not correct without rewriting
them. The v0.2.9 pair is cited in few places on `main`, and a note at each keeps
the published tag's citations resolvable.

### 0.1.46 — 2026-12-23 — drafted

**Author:** Claude, proposing PCDN-53 for I. Abbott's decision
**Change kind:** semantic
**Touches:** §5 item 7 (vendor-toolchain jobs; membership of two `build` steps);
`scripts/ci_lanes.json`, `scripts/ci_lanes.py`, `scripts/test_ci_lanes.py`;
`.github/workflows/ci.yml`; `scripts/msrv_floor_pending.json`; two receipt
values; the ESP32-S3 example lockfile; release documents
**Summary:** Records the replay of the 0.3.0 candidate onto `main` (0.1.45) and
proposes how the points where the two lines disagree are reconciled. Drafted and
unratified: nothing below the record takes effect until PCDN-53 is accepted.

#### Record of the replay

- The replay starts at `661e8ef`, the commit of 0.1.44 and 0.1.45, on `main` at
  `87d6a1f`. All 62 candidate commits of `release/v0.1.9` and the formatting
  commit `4dd9029`, which existed only locally, were processed in order. 62 were
  replayed and one was dropped: `f5ae1bc` has the same tree as `826b1c7`, already
  on `main`. The last replayed commit is `5477af1`.
- Git reported conflicts in 45 commits, 30 of them outside the generated spec
  index. No library source conflicted. The index was regenerated at every commit
  and is clean at every commit.
- The tip was compared with git's own one-step merge of the same two sides.
  Outside the 16 paths that merge conflicts in, it differs only by rewritten
  commit ids, the regenerated index and the formatting of `4dd9029`.
- Two replayed subjects differ from the originals, because they cite a commit id:
  `e8ff665` (was `7505fa8`) and `1a6ec71` (was `75d9c44`).
- The old-to-new id map is `sha-map.tsv` in the parent workspace, under
  `outputs/rlvgl-v030-rebase/`, until (f) places it in the 0.3.0 release record.
- Judgment calls. Where the candidate's text would have been false on this branch,
  the replayed commit keeps `main`'s statement beside the candidate's: `README.md`
  and `docs/CHANGELOG.md` keep the v0.2.9 to v0.2.11 history; the v0.2.8 guide
  keeps its released framing and gets a separate 0.3.0 section; the two rows for
  v0.2.8 in the release index are one row; `rlvgl-core` is written as 0.2.9; the
  "What's New in 0.2.5" section is not restored. v0.2.11 is described as tagged
  and released on GitHub on 2026-12-23, with crates.io publication in progress at
  the time of writing. In `ci.yml`, `main`'s two `build` steps follow the lane
  step and its Xtensa job follows `build`, all three unchanged.
- The receipt tables of 0.1.33, 0.1.37, 0.1.38, 0.1.40 and 0.1.41 record the
  original commits. The replayed commits have the same values except for the two
  files both lines changed. Root `Cargo.toml` (descriptor and member 0) is
  `0cb7a4dd8ba92963f4ef51d340c121d028c02627703557b70c93c54b619d601d` at `54880ff`,
  `e12cb7a8a780e5a1ec39a2208b718feb42c6f5dde00d8e5f4f52b1501a70cc90` at `ba3d57a`
  and `c2d1d5533fe2dc3de49f63b7c2287a8cd8158bd88910c2dcb0ce0ed1de425af8` at
  `8ae024c`. Root `README.md` is
  `1ff914834604c3064d8ac729c527b5fca406b5327b72c33ec6952cab2a3dc9e8` at `54880ff`.
  The `main`-side targets and the `platform/README.md` value of 0.1.42 are kept.

#### Problem

At `5477af1` these checks fail, each because the two lines meet:

| Check | Failure | Starts at |
|---|---|---|
| `ci_lanes.py check`, `test_ci_lanes.py` (`test_real_workflows_hold`) | `ci.yml/build: invokes cargo directly; run it as a lane unit` | `9327525` (was `604ca12`) |
| `msrv_floor.py`, `test_msrv_floor.py` (`test_real_record_matches_the_manifests`) | `rlvgl-core is now 0.2.9 (pending record: 0.2.8)` | `ba3d57a` (was `fada180`) |
| Gate P receipt validator | `P-WORKSPACE-SHARED: README.md`, and `platform/README.md` | `cf6d15d` (was `0750c59`) |
| ESP32-S3 example with `--locked` | the lockfile names `rlvgl-platform` 0.2.8 and `rlvgl-widgets` 0.2.7 | `54880ff` (was `c824275`) |

The receipt failure is inherited: `0750c59` changed both READMEs without an
admission and fails the same way on the original branch. The Xtensa job
`esp32s3-st7789` fails no check, but item 7 says every unit CI runs belongs to
exactly one set, and none of the four sets fits it.

#### PCDN-53 — decisions requested

- **(a) `main`'s two `build` steps.** Recommended: register both as intersection
  units of job `build` and remove the two steps from `ci.yml`. They then run on
  both lanes. Neither uses a nightly feature, so INV-C8 excludes the nightly-only
  set. The example declares `rust-version = "1.100"`, which the current stable
  (1.100.1) and every later one satisfies. Alternative: keep them as direct steps
  and exempt them in the checker, which restates commands in a workflow and
  leaves them unchecked on stable. PANEL `GATE-007` and `GATE-018` call them
  explicit CI steps; the commands still run in job `build`, and PANEL records the
  new form in its own status notes.
- **(b) The Xtensa job.** Recommended: a small `vendor_toolchain` record in
  `scripts/ci_lanes.json`, outside the four sets, and a checker rule that refuses
  any job that runs Cargo without either lane units or such a record. The checker
  does not see such a job today, so any job could bypass item 7 by calling Cargo
  directly. Alternatives: a text-only exemption in item 7, which nothing checks;
  or a `not_build_units` entry, which would be false because the job compiles.
- **(c) `rlvgl-core` in the pending record.** Recommended: change its entry from
  0.2.8 to 0.2.9. 0.2.9 was published from `main` without a declared floor, so
  adding one now would fail the Gate P drift check (CRATES-CI ERRATA-006); the
  package declares the floor at its next version, as 0.1.37 decided for every
  published version. It builds on Rust 1.88. Alternative: allocate `rlvgl-core`
  0.2.10 now, only to declare the floor.
- **(d) Receipt values.** Recommended: admit exactly the two README values below.
  Alternative: revert the README changes of `cf6d15d`, which would restore false
  release status.
- **(e) Example lockfile.** Recommended: refresh it, changing only the two version
  lines, and require the same refresh in any commit that gives a package the
  example uses a new version. Alternative: drop `--locked`, which PANEL-00 0.7.0
  forbids.
- **(f) Release documents.** Recommended: the corrections listed below.
- **(g) How the 0.3.0 pull request lands.** Recommended: as a merge commit, never
  a squash or a rebase. This follows the owner's direction of 2026-12-22
  ("retaining contribution via merge commit") and keeps every rewritten citation
  resolvable. Alternative: a squash merge, which removes all cited commits from
  `main`'s history.

#### Proposed normative text (§5 item 7, Standards Action)

In the first paragraph of item 7, replace "Each unit CI runs belongs to exactly
one set:" with:

> Each unit CI runs belongs to exactly one set, except a vendor-toolchain job as
> defined below:

After the paragraph that begins "Membership is recorded once", insert:

> A **vendor-toolchain job** builds a target that only a vendor's compiler fork
> supports, so neither dated cohort nor the declared floor can run it. It belongs
> to no set and is not evidence for any lane. It MUST be recorded in
> `scripts/ci_lanes.json` under `vendor_toolchain` with its workflow, job, exact
> toolchain version and reason; MUST install exactly that version; MUST NOT run
> lane units or prepare a cohort; and is subject to INV-C9. It MUST pass on the
> exact release ref. Adding, removing or re-pinning one requires a §15 amendment
> (Specification Required). `scripts/ci_lanes.py check` MUST refuse a job that
> invokes Cargo and neither runs lane units nor is recorded here.

At the end of item 7's declared-floor paragraph, append:

> A version published before its package declared the floor is recorded in
> `scripts/msrv_floor_pending.json` at that published version, whichever branch
> published it.

Item 6, the four sets, INV-C1 to INV-C9 and the declared floor are unchanged.

#### Admitted changes if accepted

- `scripts/ci_lanes.json`: two intersection units of `ci.yml` job `build`, placed
  after `host-test`: `platform-st7789-wire`, running
  `cargo test -p rlvgl-platform --features st7789 --test st7789_wire --target x86_64-unknown-linux-gnu --verbose`,
  and `esp32s3-st7789-scene`, running
  `cargo test --manifest-path examples/esp32s3-st7789/Cargo.toml --target x86_64-unknown-linux-gnu --locked --verbose`;
  and one `vendor_toolchain` entry: `.github/workflows/ci.yml`, job
  `esp32s3-st7789`, toolchain "esp-rs/xtensa-toolchain@v1.7.0, Xtensa Rust
  1.100.0.0", with its reason.
- `.github/workflows/ci.yml`: remove the steps "ST7789 host wire test (st7789
  feature)" and "ESP32-S3 ST7789 example host scene test" from job `build`. The
  job `esp32s3-st7789` does not change. This supersedes, for this branch, the
  exact step admissions of 0.1.42 and 0.1.43; the commands stay the same.
- `scripts/ci_lanes.py` and `scripts/test_ci_lanes.py`: the `vendor_toolchain`
  rules above, with negative controls for an unrecorded job, a recorded job that
  runs lane units, and an entry without a toolchain.
- `scripts/msrv_floor_pending.json`: `"rlvgl-core": "0.2.9"`. The record keeps 22
  packages.
- `examples/esp32s3-st7789/Cargo.lock`: `rlvgl-platform` 0.2.8 → 0.3.0 and
  `rlvgl-widgets` 0.2.7 → 0.3.0; no other line.
- `README.md`: once crates.io shows `rlvgl` 0.2.11, replace the opening of the
  v0.2.11 sentence with "The v0.2.11 patch release (tag `v0.2.11` at `87d6a1f`,
  2026-12-23) published only `rlvgl` 0.2.11, and every other package kept its
  released version. It adds a detached ESP32-S3 + ST7789 example,". No other
  README change.
- Exactly these receipt replacements; every other receipt byte stays exact:

| Receipt path | Old | New |
|---|---|---|
| `/workspaces/0/members/0/shared_files/0/sha256 (README.md)` | `1ff914834604c3064d8ac729c527b5fca406b5327b72c33ec6952cab2a3dc9e8` | `0259ae11bbbb0daad37629137989882651d0da2a64c2d55ed21145ec3cfe2ed7` with the README sentence above; `f4693ee9a7044e12a362527753d4e5d35af378b2bb067cba31454fda4fcf08d4` if it lands before that publication |
| `/workspaces/0/members/41/shared_files/0/sha256 (platform/README.md)` | `33407a0e263cf30841ee94ee9f0f4877123c506d9ddf7ddab0f7b0bae43576c2` | `124424b0dc30556209bf014c8e9284b8a8207298c1e4f92f683b95b8e74c49f2` |

- `docs/releases/v0.3.0.md`: the current branch and base commit in the status
  paragraph; `rlvgl-core` 0.2.9, published in v0.2.9, in its own allocation row;
  the ST7789 driver fixes and the ESP32-S3 example that arrive from v0.2.10 and
  v0.2.11; 22 pending packages instead of 23; a statement that the recorded
  verification was gathered on the original commits; the merge-commit rule and the
  branch rename in "Before tagging"; and the old-to-new commit map.
- `docs/CHANGELOG.md`: the candidate's branch name and v0.2.11's publication
  state. `docs/releases/README.md` and `docs/releases/v0.2.11.md`: v0.2.11's
  publication state. `docs/releases/owned-bridge-maintenance.md`: point to the
  0.3.0 record for the current source, and add `rlvgl-chips-stm` 0.2.1 and
  `rlvgl-playit` 0.2.5 to the 0.3.0 order. `docs/panel/PANEL-00-CONCEPTS.md`:
  status notes for `GATE-007` and `GATE-018`, written by the PANEL family.
- The `AGENTS.md` mirror and the regenerated spec index.

No library source, manifest, version, root lockfile, Ratatui or vendor pin
changes.

#### Evidence

Local checks in WSL on exported copies of `5477af1`, not hosted CI:

- With the changes above applied to a scratch copy, the receipt validator,
  `ci_lanes.py check` (82 units), `test_ci_lanes.py` with the new controls,
  `test_msrv_floor.py`, `test_ci_nightly_cohort.py`, `test_publish_workflows.py`
  and `test_crates_ci_package.py` all pass.
- Both proposed intersection units pass on stable 1.100.1 and on
  `nightly-2026-12-21`: 12 wire tests and 4 scene tests.
- `cargo check --locked -p rlvgl-core` passes on Rust 1.88. The complete floor
  lane was not run.
- With the refreshed lockfile, the example builds for the ESP32-S3 on Xtensa Rust
  1.100.0.0 with `--release --locked`; its source needs no change for
  `rlvgl-platform` 0.3.0.
- `cargo fmt --all -- --check` passes on `nightly-2026-12-21` and fails without the
  replayed `4dd9029`.
- By path, no package that keeps its version has a changed package input since
  `87d6a1f`; eight packages have new versions.

Not run: the workspace build, Clippy and tests, `scripts/pre-commit.sh`, the ARM
firmware jobs and Gate P staging. The environment lacks `libudev-dev` and
`arm-none-eabi-gcc`.

#### Boundary

This entry records the replay and a proposal only. It changes no code, workflow,
script, manifest, receipt or lockfile, and the failures above remain until it is
accepted. No tag, publication, parent gitlink, hardware result or phase closure is
claimed.

#### Rationale

Each failure has one cause: `main` added CI steps, a published `rlvgl-core` and a
locked example while the candidate added the rules that govern them. Fitting
`main`'s additions into the candidate's rules keeps those rules whole. The
Xtensa job is the one case the rules did not foresee, and a recorded category that
the checker enforces is smaller and safer than an unwritten exception.

### 0.1.47 — 2026-12-23 — ratified

**Author:** Claude, recording I. Abbott's acceptance of PCDN-53
**Change kind:** semantic
**Touches:** §5 item 7 (vendor-toolchain jobs; the declared-floor paragraph);
the changes 0.1.46 admits
**Summary:** The owner accepted PCDN-53 as drafted: all of (a) to (g), each with
its recommended resolution. §5 item 7 takes the text proposed in 0.1.46.

#### Direction

The owner was asked on 2026-12-23: "Do you ratify CRATES-CI amendment 0.1.46
(PCDN-53) as drafted?" The owner answered: "Ratify". The accepted content is
0.1.46 as it stands at commit `8b52286`. Before the answer, the owner was told in
plain words that under (b) a failing Xtensa job blocks a release.

#### Decisions accepted

- **(a)** `main`'s two ST7789 test steps become intersection units of job
  `build`, on both lanes, and leave `ci.yml`.
- **(b)** The Xtensa job is recorded under `vendor_toolchain`, outside the four
  sets, and the checker enforces the record. The job MUST pass on the exact
  release ref.
- **(c)** `rlvgl-core` is recorded as 0.2.9 in `scripts/msrv_floor_pending.json`.
- **(d)** Exactly the two README receipt values of 0.1.46 are admitted.
- **(e)** The ESP32-S3 example lockfile is refreshed, and any commit that gives a
  package the example uses a new version refreshes it again.
- **(f)** The release documents are corrected as 0.1.46 lists.
- **(g)** The 0.3.0 pull request lands as a merge commit, never a squash or a
  rebase.

#### Effect and boundary

This commit applies 0.1.46's normative text to §5 item 7 word for word, mirrors
the decisions in `AGENTS.md` and regenerates the spec index. It changes nothing
else. The changes 0.1.46 admits land in later commits, and the failures it lists
remain until they do. No tag, publication, parent gitlink, hardware result or
phase closure is claimed.

#### Rationale

Recording acceptance before implementation keeps the authority ahead of the
change, as in 0.1.27.

### 0.1.48 — 2026-12-23 — amended

**Author:** Claude, recording I. Abbott's decisions of 2026-12-23 (PCDN-54)
**Change kind:** semantic (Standards Action, ratified by the owner's answer)
**Touches:** §5 item 7 (jobs that invoke Cargo; `not_build_units`);
`scripts/ci_lanes.json`, `scripts/ci_lanes.py`, `scripts/test_ci_lanes.py`; the
"Before tagging" steps of `docs/releases/v0.3.0.md`
**Summary:** The lane checker also follows the shell scripts a workflow step
names, the two publish jobs are recorded as non-building jobs, and the Xtensa
job's release requirement is met for 0.3.0 by a step before tagging.

#### Finding

0.1.46's sentence, as ratified in 0.1.47, refuses "a job that invokes Cargo". The
checker written for it saw only `cargo` typed in a workflow step. A survey of
every job in the seven workflows at `e1efb48` found three jobs that invoke Cargo
only through a script and run no lane units:

| Job | Script | Cargo commands | Record at `e1efb48` |
|---|---|---|---|
| `publish.yml` / `publish` | `scripts/publish_changed.sh` | `cargo metadata`, `cargo publish --no-verify` | none |
| `publish-continue.yml` / `publish` | the same script, copied to `/tmp` | the same | none |
| `gate-p-shards.yml` / `stage` | `scripts/crates_ci_stage.sh` | `cargo metadata`, `cargo package --no-verify` | `not_build_units` |

None of them compiles. The ratified sentence stands as the intent; the amendment
makes its text and the checker agree.

#### PCDN-54 — decisions

- **(a) How far the checker reaches.** The owner chose "Follow scripts
  (Recommended)". The option read: "The checker also follows shell scripts a step
  calls, so an indirect Cargo call is caught too. The two publish jobs are
  recorded as non-building jobs, alongside Gate P's staging job, and the rule's
  text says such a record counts. This closes the bypass the rule was written
  for." The question ended: "Your choice is recorded as ratifying a short
  follow-up amendment (0.1.48)." Rejected: "Direct steps only".
- **(b) The Xtensa job at release.** The owner chose "Pre-tag checklist step
  (Recommended)". The option read: "The 0.3.0 'Before tagging' list gains a step:
  run the CI workflow on the exact release commit and require it green, Xtensa
  job included, before the tag is created. No workflow change, and a failure of
  Espressif's download servers cannot break a publish run midway." Rejected:
  "Publish workflow requires it".

#### Admitted changes

- `scripts/ci_lanes.json`: `not_build_units` entries for job `publish` of
  `publish.yml` and of `publish-continue.yml`, each with its reason.
- `scripts/ci_lanes.py`: the rule follows every `.sh` file under `scripts/` that a
  step names, whether the step runs, sources or copies it, and every such file
  those scripts name in turn. A script copied to another path or name and run
  from there is covered, because the copying step names it. Comment lines do not
  count.
- `scripts/test_ci_lanes.py`: negative controls for a job that reaches Cargo only
  through a script, for a publish job without its record, and for a copied script.
- `docs/releases/v0.3.0.md`: the step below.

**What the checker does not follow.** Python scripts, including Python embedded in
a shell script, `make` targets, actions named by `uses:`, scripts outside
`scripts/`, and a command name held in a variable. A job that reaches Cargo only
that way is still bound by item 7, but the checker does not see it.

#### The Xtensa job at release

For 0.3.0, item 7's "MUST pass on the exact release ref" is met by a step in the
release record, not by a workflow change: run `ci.yml` on the exact release commit
and require every job green, the Xtensa job `esp32s3-st7789` included, before the
tag is created. The quarantine job `stm32h747i-disco-fatfs` is the one job that
cannot be green: item 7 makes it show its real failure and excludes it from the
release decision while CRATES-CI ERRATA-003 is open. **The publish workflows do
not enforce this step.** They require Gate P, which does not include the Xtensa
job.

#### Boundary

This commit changes governance text only: this document, `AGENTS.md` and the
regenerated spec index. The admitted changes land in later commits, with those of
0.1.46. No workflow change follows from this entry. No tag, publication, parent
gitlink, hardware result or phase closure is claimed.

#### Rationale

A rule that any one-line script can step around does not protect the lanes.
Following the scripts a step names covers how the workflows reach Cargo today, and
stating the limit keeps a passing check from being read as more than it is.

### 0.1.49 — 2026-12-23 — amended

**Author:** Claude, recording I. Abbott's decisions of 2026-12-23 on corrected
facts (PCDN-54)
**Change kind:** semantic (Standards Action, ratified by the owner's answer)
**Touches:** §5 item 7 (`not_build_units`); 0.1.48 (Finding, PCDN-54 (a), the
Xtensa job at release); `scripts/ci_lanes.json` reasons; annotations in 0.1.29
and 0.1.40
**Summary:** Corrects a false statement in 0.1.48: the publish and staging jobs do
compile. The owner decided again how they are recorded, and how the step before
tagging reads.

#### Error corrected

0.1.48's Finding says "None of them compiles." That is false. The survey behind it
did not follow scripts that run other scripts.

- `scripts/publish_changed.sh`, when it publishes `rlvgl-chips-stm`, and
  `scripts/crates_ci_stage.sh`, when it stages that crate, run
  `scripts/stm32_afdb_pipeline.sh`.
- That pipeline runs `cargo test -p rlvgl-chips-stm --lib` and
  `cargo test -p rlvgl-chips-stm --test db_format`, so it compiles.
- 0.3.0 publishes `rlvgl-chips-stm` 0.2.1, so its publish run compiles.
- The same pipeline is the lane unit `boards-afdb`, in the intersection set. The
  condition 0.1.48 wrote, "compiles nothing that belongs to a lane", is therefore
  false for all three jobs.

The owner's first answer on PCDN-54 (a) was given on this wrong premise: the
question said the publish jobs do "no compiling". The part of that answer about
the checker's reach, "Follow scripts", does not depend on it and stands. The owner
then decided the recording on the corrected facts. 0.1.48 is left as committed.

#### Decisions

- **How the three jobs are recorded.** The question began: "Correction: my last
  question said the two publish jobs and Gate P's staging job do no compiling. That
  was wrong." The owner chose "Record them truthfully (Recommended)". The option
  read: "They stay recorded as non-building jobs, with the definition corrected to:
  a job that packages or publishes and is not evidence for any lane; anything it
  compiles must also be a lane unit. The three reasons say what the jobs really
  compile. No workflow or release script changes." Rejected: "Remove the compile
  step".
- **How the step before tagging reads.** The owner chose "All green except
  quarantine (Recommended)". The option read: "The step requires every job green,
  the Xtensa job included, except quarantine jobs, which the lane rules already
  exclude from the release decision. Whoever tags checks the job list, not the
  run's overall color." Rejected: "Truly all green".

#### The condition holds today

Every script the three jobs run was read. The two `cargo test` commands above are
the only ones that compile, and `boards-afdb` runs the whole pipeline on both
lanes. The other Cargo commands are `cargo metadata`, `cargo publish --no-verify`,
`cargo package` with `--no-verify` or `--list`, and `cargo fmt` in
`scripts/gen_ioc_bsps.sh`; none compiles.

#### Admitted changes

- `scripts/ci_lanes.json`: true reasons for the three `not_build_units` entries.
  This replaces "it never invokes rustc" in the `stage` entry, which 0.1.40 had
  already noted as inaccurate.
- `scripts/ci_lanes.py` and `scripts/test_ci_lanes.py`: a check, with a negative
  control, that a script which compiles in a `not_build_units` job is run by a lane
  unit. Its limits are those 0.1.48 lists.

#### The step before tagging

For 0.3.0: run `ci.yml` on the exact release commit and require every job green,
the Xtensa job `esp32s3-st7789` included, except quarantine jobs, before the tag is
created. Today the only quarantine job is `stm32h747i-disco-fatfs`. It is red by
design, so the run as a whole ends red: read the job list, not the run's overall
color. The publish workflows do not enforce this step.

#### Boundary

This commit changes governance text only: this document, `AGENTS.md` and the
regenerated spec index. No workflow or release script changes. No tag,
publication, parent gitlink, hardware result or phase closure is claimed.

#### Rationale

The record shows the wrong premise and its correction instead of replacing it, so
the first answer is not read as made on true facts. Requiring a lane unit for
anything such a job compiles keeps the record from becoming a way around the
lanes.

### 0.1.50 — 2026-12-23 — amended

**Author:** Claude, recording facts for the 0.3.0 release record
**Change kind:** editorial
**Touches:** notes on 0.1.46 (README receipt value; v0.2.11 publication state)
and on 0.1.49 (how the scripts were read); no gate, invariant, version, workflow
or normative text
**Summary:** Records which README receipt value of 0.1.46 applies, the state of
v0.2.11's publication, and a more exact account of the reading behind 0.1.49. The
release-document corrections that 0.1.46 (f) admits follow in the next commit.

#### Notes

- **How the scripts were read (0.1.49).** 0.1.49 says "Every script the three jobs
  run was read." That is stronger than what was done.
  `scripts/stm32_afdb_pipeline.sh` and `scripts/gen_ioc_bsps.sh` were read in
  full. In the other shell scripts and the Python helpers, every Cargo, `rustc`
  and subprocess call was searched for and read in context. Nothing else that
  compiles was found. 0.1.49's decisions do not change.
- **Root `README.md` receipt value (0.1.46, 0.1.47 (d)).** 0.1.46 lists two values
  and ties the choice to v0.2.11's publication. `rlvgl` 0.2.11 is not on crates.io,
  so the README keeps its text and the value admitted is
  `f4693ee9a7044e12a362527753d4e5d35af378b2bb067cba31454fda4fcf08d4`. The
  `platform/README.md` value is the one 0.1.46 lists, `124424b0…`. If crates.io
  shows 0.2.11 before 0.3.0 is tagged, 0.1.46 already admits the replacement README
  sentence together with its value, `0259ae11…`.
- **v0.2.11's publication.** 0.1.46's record of the replay describes v0.2.11 "with
  crates.io publication in progress at the time of writing". As of 2026-12-24
  02:21 UTC: tag `v0.2.11` is at `87d6a1f`; its GitHub release was published at
  2026-12-24 00:34 UTC; and crates.io's newest `rlvgl` is 0.2.10. Publish run
  51474302033 on the tag started at 00:34 UTC and failed at 01:17 UTC in Gate P's
  last job, at the step "Require newest nightly at Gate P completion". The
  2026-12-24 nightly had been published at 01:14 UTC, during the run. Every other
  Gate P job succeeded, and the `publish` job was skipped, so the run published
  nothing.

#### Boundary

This commit changes governance text only: this document, `AGENTS.md` and the
regenerated spec index. No tag, publication, parent gitlink, hardware result or
phase closure is claimed.

#### Rationale

Ratified entries are not edited, so a correction to one is a new entry. A dated
publication state can be checked and replaced; "in progress" could not.

### 0.1.51 — 2026-12-24 — drafted

**Author:** Claude, proposing PCDN-55 for I. Abbott's decision
**Change kind:** semantic
**Touches:** §5 item 7 membership (the quarantine member; one proposed
intersection unit); ERRATA-003; `platform/Cargo.toml`,
`platform/src/lib.rs`, `platform/src/sd_fatfs_adapter.rs`;
`examples/stm32h747i-disco/Cargo.toml`; `.github/workflows/ci.yml`;
`scripts/ci_lanes.json`, `scripts/test_ci_lanes.py`; root `Cargo.lock`; manifest
and file receipts; release and package documents
**Summary:** Proposes to remove the `fatfs_nostd` feature and its adapter from
`rlvgl-platform` 0.3.0, which resolves ERRATA-003 by removing what cannot build.
Drafted and unratified: nothing below takes effect until PCDN-55 is accepted
together with the LPAR-09 amendment of the same date.

#### Finding

On pull request #235 the hosted `ci.yml` run 51581773433 passed every job except
the quarantine member `disco-firmware-fatfs`, which exited 101. The owner asked
why a job that used to be green now fails, and then asked what a repair would
take.

- **The job never passed.** On `main` it is `continue-on-error: true` and its
  build ends with `|| true` (ERRATA-003). This line removed both masks under
  0.1.27.
  The masks date from the commit that added the job, `07240d0` (2026-04-08).
- **The feature cannot build on any released crate.** `fatfs_nostd` enables
  `fatfs` 0.3 without `std` (`platform/Cargo.toml:57`, `:82`). `fatfs` 0.3.6
  (January 2023) is the newest release and, without `std`, requires `core_io`.
  `core_io`'s newest release is `0.1.20210325`; its build script rejects every
  compiler newer than March 2021.
- **The code behind it is one module with no caller.**
  `platform/src/sd_fatfs_adapter.rs` (160 lines) exports `FatfsBlockStream` and
  `mount_and_list_assets`. Nothing in the workspace calls either. The DISCO
  example reads FAT volumes through `embedded-sdmmc` under `sd_storage`. The
  module also imports `core_io` directly, which `rlvgl-platform` does not declare
  as a dependency; by inspection that would not resolve even if `core_io` built.
- **A ratified document relies on it.** LPAR-09 names the adapter as a building
  block of a FATFS asset source that is not implemented yet. That is recorded as
  [LPAR ERRATA-001](../concepts/LPAR-ERRATA.md), with a drafted LPAR-09 §15
  amendment that withdraws the reliance.
- **It is published.** `rlvgl-platform` 0.2.8 on crates.io carries the feature.
  Removing a Cargo feature is a breaking change. `rlvgl-platform` 0.3.0 is
  already a breaking release (0.1.33); after it is published, removal would need
  the next breaking version.

#### PCDN-55 — decisions requested

- **(a) Remove the feature and the adapter.** Recommended. In
  `platform/Cargo.toml`, remove the optional `fatfs` dependency that carries
  `core_io` (line 57) and the feature `fatfs_nostd` (line 82). Delete
  `platform/src/sd_fatfs_adapter.rs` and its two `cfg` blocks in
  `platform/src/lib.rs`. The separate `fatfs` feature, which forwards to
  `rlvgl-core`, and the `fatfs` dev-dependency stay.
  Alternatives:
  - *Leave it quarantined.* `ci.yml` stays red on every commit, and removal later
    is a breaking change.
  - *Rewrite the adapter on `embedded-sdmmc`.* That is new code with no caller,
    needs LPAR-09 to choose a FAT implementation first, and needs a bench round to
    be evidence of anything.
  - *Patch `core_io`.* A `[patch]` section does not reach users of a published
    crate, and the missing dependency declaration remains.
- **(b) The example.** Recommended: remove `fatfs_nostd` from
  `examples/stm32h747i-disco/Cargo.toml` and the build command that names it
  from the example's README and `docs/CROSS-TESTING.md`. The example is not
  published.
- **(c) The quarantine member.** Recommended: remove unit `disco-firmware-fatfs`
  from `scripts/ci_lanes.json` and job `stm32h747i-disco-fatfs` from `ci.yml`.
  The quarantine set stays defined in §5 item 7 and becomes empty. The checker
  already refuses a quarantine unit whose errata is resolved. The tests in
  `scripts/test_ci_lanes.py` that use this unit and this job as their subject are
  rewritten onto a synthetic quarantine unit and another real job, and each MUST
  be shown to go red when the masking it guards against is introduced.
- **(d) Keep the SD firmware build covered.** The removed unit was the only one
  that builds the example with `sd_storage`. Recommended: add intersection unit
  `disco-firmware-sd` to job `stm32h747i-disco`, building
  `--features cm7,sd_storage`. It is admitted only if it passes on both lanes in
  the CI image before the implementing commit; if it does not, it is not added
  and the result is recorded. Moving a unit into the intersection set is Expert
  Review under item 7. Alternative: accept the lost coverage; `rlvgl-platform`'s
  own board check and Clippy units still build `sd_storage`.
- **(e) Receipts and lockfile.** Recommended: admit exactly the receipt
  replacements that (a), (b) and (f) cause, for these paths only:
  `rlvgl-platform`'s manifest, `platform/src/lib.rs` and `platform/README.md`,
  and `rlvgl-example-disco`'s manifest. The implementing entry lists each old and
  new value, as 0.1.38 did; every other receipt byte stays exact. Root
  `Cargo.lock` loses `core_io` and whatever only `core_io` required; no other
  package version changes.
- **(f) Documents.** Recommended: `platform/OPTIONS.md` and `platform/README.md`
  drop the feature. The 0.3.0 release record lists the removal under breaking
  changes, drops the known limitation, and its "Before tagging" step 7 no longer
  names an exception. `docs/CHANGELOG.md` records the removal. ERRATA-003 moves
  to 🟢 once the hosted run is recorded. Historical mentions stay as written:
  earlier §15 entries, the v0.1.9 changelog line, `docs/concepts/DCB-02c-A.md`
  and the generated CPY evidence.
- **(g) Coupling with LPAR-09.** Recommended: this entry and the LPAR-09 §15
  amendment of 2026-12-24 are ratified together or not at all, and the removal is
  implemented only after both.

#### Normative text

§5 item 7 is unchanged. The quarantine set keeps its definition and has no
member. If (d) is accepted, `disco-firmware-sd` is an intersection unit like any
other. No invariant, gate, version allocation or declared floor changes.

#### Verification planned

None of this has been run. After ratification, before the pull request is
updated:

- The firmware units, `disco-firmware-sd` included if (d) is accepted, pass on
  both lanes in the CI image.
- `scripts/ci_lanes.py check` and `scripts/test_ci_lanes.py` pass, and each
  rewritten test is shown red with its fault injected, then green.
- `cargo metadata --locked` passes for the root workspace, and root `Cargo.lock`
  has no `core_io` package.
- The Gate P receipt validator passes with exactly the replacements of (e).
- Hosted `ci.yml` on the pull request is green in every job, with no quarantine
  exception, and Gate P is green.

#### Boundary

This entry is a proposal only. It changes no code, workflow, script, manifest,
receipt or lockfile. The quarantine job stays red until the removal lands. No
tag, publication, parent gitlink, hardware result or phase closure is claimed.

#### Rationale

A feature that has never built, has no caller and depends on a crate abandoned
in 2021 is not something a repair can restore. Removing it in the release that
is already breaking costs users nothing they could have used. Adding a working
FAT feature later is not a breaking change, so removal closes no door, and it
lets the release gate read "every job green" without an exception.

### 0.1.52 — 2026-12-26 — ratified

**Author:** Claude, recording I. Abbott's acceptance of PCDN-55
**Change kind:** semantic
**Touches:** §5 item 7 membership (the quarantine member; one conditional
intersection unit); ERRATA-003; the changes 0.1.51 admits
**Summary:** The owner accepted PCDN-55 as drafted: all of (a) to (g), each with
its recommended resolution, together with the LPAR-09 §15 amendment of
2026-12-24. The text of §5 item 7 is unchanged.

#### Direction

The owner was asked: "Do you ratify PCDN-55 together with the LPAR-09 amendment,
as drafted?" The owner answered on 2026-12-26: "Ratify". The accepted content is
0.1.51 as it stands at commit `d4548d7`, and the LPAR-09 §15 entry of 2026-12-24
as it stands at commit `5fecf65`. Before the answer, the owner was told in plain
words:

- the removal is a breaking change in `rlvgl-platform` 0.3.0;
- (d) had not been verified, and the unit is not added if the build fails;
- implementation needs further commits, a push on the owner's word and a full
  CI run on pull request #235 before the merge.

#### Decisions accepted

- **(a)** `rlvgl-platform` loses the optional `fatfs` dependency that carries
  `core_io`, the feature `fatfs_nostd`, `platform/src/sd_fatfs_adapter.rs` and
  its two `cfg` blocks in `platform/src/lib.rs`. The `fatfs` feature that
  forwards to `rlvgl-core` and the `fatfs` dev-dependency stay.
- **(b)** The DISCO example loses its `fatfs_nostd` feature, and the build
  command that names it leaves the example's README and
  `docs/CROSS-TESTING.md`.
- **(c)** Unit `disco-firmware-fatfs` leaves `scripts/ci_lanes.json` and job
  `stm32h747i-disco-fatfs` leaves `ci.yml`. The quarantine set stays defined and
  has no member. The tests that used this unit and job are rewritten, and each
  MUST be shown red with its fault injected.
- **(d)** Intersection unit `disco-firmware-sd` (`--features cm7,sd_storage`) is
  added to job `stm32h747i-disco` only if it passes on both lanes in the CI
  image before the implementing commit. If it does not pass, it is not added and
  the result is recorded.
- **(e)** Receipt replacements are admitted for exactly four paths:
  `rlvgl-platform`'s manifest, `platform/src/lib.rs`, `platform/README.md` and
  `rlvgl-example-disco`'s manifest. The entry that follows the implementation
  lists each old and new value. Root `Cargo.lock` loses `core_io` and whatever
  only `core_io` required; no other package version changes.
- **(f)** The documents are updated as 0.1.51 lists. ERRATA-003 moves to 🟢 only
  once a hosted run without a quarantine member is recorded.
- **(g)** This acceptance and the LPAR-09 acceptance are recorded in the same
  commit.

#### Effect and boundary

This commit records the acceptance, mirrors it in `AGENTS.md`, applies the
LPAR-09 amendment to LPAR-09 §0 to §14, updates the CRATES-CI and LPAR errata
logs and regenerates the spec index. It changes no code, workflow, script,
manifest, receipt or lockfile. The removal lands in later commits that cite
ERRATA-003 and LPAR ERRATA-001, and the quarantine job stays red until it does.
None of the verification 0.1.51 plans has been run at this commit. No tag,
publication, parent gitlink, hardware result or phase closure is claimed.

#### Rationale

Recording acceptance before implementation keeps the authority ahead of the
change, as in 0.1.27 and 0.1.47.

### 0.1.53 — 2026-12-27 — amended

**Author:** Claude, recording the implementation of PCDN-55
**Change kind:** editorial
**Touches:** notes on 0.1.51 and 0.1.52 (the receipt values of (e); the result
of (d); the tests of (c); one part of (b) left undone); no gate, invariant,
version, workflow or normative text
**Summary:** Records what commit `cbd6ca6` did under PCDN-55, each receipt value
it replaced, what was checked, and two errors in 0.1.51 (e).

#### Notes

- **Receipt values ((e)).** `cbd6ca6` replaced three values in
  `scripts/crates_ci_workspace_contexts.json`:

  | Path | Old | New |
  |---|---|---|
  | `platform/Cargo.toml` (manifest) | `e80eaef702449798cab4d0c6c89b6e9bbe99dd450ebf46543b63034811c91647` | `bc16b03a5afdcf45db5118995251f575a49d2c81bce0f74f5cb33430b46622ba` |
  | `platform/README.md` (shared file) | `124424b0dc30556209bf014c8e9284b8a8207298c1e4f92f683b95b8e74c49f2` | `5f1504557856e6df1463d61076a9e1f6c02ae35ff2231480eef2f7d31ff52170` |
  | `examples/stm32h747i-disco/Cargo.toml` (manifest) | `34aa3202b2958d1b68282dfe71bdadba97003fe4003dd920dea2123279f783ea` | `f9d3bcc80b6c85c171f3ec430aaf585d1c4ba00317e9579afc8e1055dcfc1ac2` |

  Every other receipt byte is unchanged.
- **Two errors in 0.1.51 (e).** Both are the author's.
  - It lists `platform/src/lib.rs`. The receipt holds no value for that file: it
    records each package's target paths, not their contents, and the target list
    did not change.
  - It omits `examples/stm32h747i-disco/README.md`, which the receipt does
    fingerprint and which (b) tells the implementer to change. `cbd6ca6`
    therefore left that README untouched. 0.1.54 takes it up.
- **Lockfile ((e)).** Root `Cargo.lock` lost `core_io 0.1.20210325`,
  `rustc_version 0.1.7`, `semver 0.1.20` and the `core_io` line under `fatfs`.
  Nothing else in it changed.
- **(d) admitted.** Before `cbd6ca6`, the `cm7,sd_storage` firmware build passed
  in the CI image at `c10a17b`, whose code is the same, on `nightly-2026-12-24`
  and on stable 1.100.1. `disco-firmware-sd` is an intersection unit of job
  `stm32h747i-disco`. It runs ahead of `disco-firmware`, so the binary that job
  measures and uploads is still the plain `cm7` build.
- **(c) tests.** `scripts/test_ci_lanes.py` has 42 tests.
  - The quarantine controls use a synthetic quarantine unit with its own errata
    entry. The masking controls use job `stm32h747i-disco`.
  - Three controls are new: errata cited by a unit outside quarantine, a failing
    quarantine unit reported by the runner, and step-level `continue-on-error`.
  - Nine guards in `scripts/ci_lanes.py` were switched off one at a time. Each
    time exactly the test covering that guard failed, and all 42 passed again
    once the file was restored.
- **Checked at `cbd6ca6`, in the CI image on the build host, 2026-12-26.**
  - `scripts/ci_lanes.py check`: 82 units, invariants hold.
  - Every `scripts/test_*.py` passes except `test_cpy_evidence.py`, which fails
    in the same three tests as at `c10a17b`.
  - `ci.yml` job `stm32h747i-disco`: all five units pass on nightly and on stable.
  - The floor lane passes on Rust 1.88, with `--locked`.
  - Gate P staging (`scripts/crates_ci_stage.sh`) and the stage pack pass, so the
    receipt validator accepts these replacements.
  - `ci.yml` job `build` passes on nightly.
- **Not run at `cbd6ca6`.** `build` on stable, the Gate P shards other than
  staging, hosted CI, Gate R and any bench round.

#### Boundary

This commit changes governance text only: this document, `AGENTS.md`, the two
errata logs and the regenerated spec index. ERRATA-003 stays 🟡 until a hosted
run without a quarantine member is recorded. No tag, publication, parent
gitlink, hardware result or phase closure is claimed.

#### Rationale

0.1.52 requires the entry after the implementation to list each receipt value.
Ratified entries are not edited, so the two errors in 0.1.51 (e) are recorded
here.

### 0.1.54 — 2026-12-27 — amended

**Author:** Claude, recording I. Abbott's decision on PCDN-56
**Change kind:** semantic
**Touches:** the receipt replacements 0.1.51 (e) admits (one more path);
`examples/stm32h747i-disco/README.md`
**Summary:** Owner-decided PCDN-56 admits one more receipt replacement, for the
DISCO example's README, so that 0.1.51 (b) can be completed.

#### Direction

0.1.51 (b) removes the `fatfs_nostd` build command from the example's README.
0.1.51 (e) admits receipt replacements "for these paths only" and does not list
that README, which the receipt fingerprints (0.1.53). The owner was asked on
2026-12-26:

> PCDN-55 (b) says to take the removed fatfs_nostd build command out of the
> DISCO example's README (examples/stm32h747i-disco/README.md). That README is
> fingerprinted in the publish receipt, and my list in (e) left it out. Do you
> admit one more receipt value, for that README only?

The choices were "Admit it (Recommended)" and "Leave README as is". The owner
answered: "Admit it (Recommended)".

#### Decision

- The README's SD section gives the `cm7,sd_storage` build and no longer names
  `fatfs_nostd` or `sd_fatfs_adapter`.
- Exactly one further receipt value is replaced: the shared-file value of
  `examples/stm32h747i-disco/README.md` under `rlvgl-example-disco`, now
  `8dd50f2cb9eaa6263625dd26215b88c6f9c8450196eac192d810efd028b50c6f`. The entry
  that follows the change lists the new value.
- Nothing else is admitted.

#### Boundary

This commit changes governance text only. The README and its receipt value
change in the next commit. No tag, publication, parent gitlink, hardware result
or phase closure is claimed.

#### Rationale

Two decisions of one ratified entry disagreed. The owner chose between them;
the implementer did not.

### 0.1.55 — 2026-12-27 — amended

**Author:** Claude, recording the change PCDN-56 admits
**Change kind:** editorial
**Touches:** note on 0.1.54 (the receipt value);
`examples/stm32h747i-disco/README.md`; no gate, invariant, version, workflow or
normative text
**Summary:** Lists the receipt value replaced for the DISCO example's README and
says what the README's SD section now contains. With this commit 0.1.51 (b) is
complete.

#### Notes

- **Receipt value (0.1.54).** One value in
  `scripts/crates_ci_workspace_contexts.json` is replaced:

  | Path | Old | New |
  |---|---|---|
  | `examples/stm32h747i-disco/README.md` (shared file) | `8dd50f2cb9eaa6263625dd26215b88c6f9c8450196eac192d810efd028b50c6f` | `60a18a0d385fe865cd96fac40089cfd61499e159a37f956d064435d09d0de16a` |

  Before the commit every receipt path was compared with its file. Only this
  one differed.
- **The README's SD section.**
  - The build command is `--features "cm7,sd_storage"`.
  - It says FAT volumes are read through `embedded-sdmmc` and that the example's
    storage browser lists the card.
  - It says `fatfs_nostd` and `sd_fatfs_adapter` were removed in 0.3.0.
- **One removal beyond the build command.** The section listed three on-screen
  indicators: `asset: <name>`, `SD: no assets` and `SD: mount/list failed`. No
  source under `examples/stm32h747i-disco`, `examples/apps` or `platform/src`
  prints any of them. They described the path that never built, so the list is
  removed and the section says so.

#### Boundary

This commit changes that README, its one receipt value, this document and the
regenerated spec index. Nothing else has been run at this commit. No tag,
publication, parent gitlink, hardware result or phase closure is claimed.

#### Rationale

0.1.54 requires the entry after the change to list the new value.
