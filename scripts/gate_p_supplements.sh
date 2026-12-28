#!/usr/bin/env bash
# scripts/gate_p_supplements.sh - Exact release supplements (Gate P supplements shard).
# The commands live in scripts/ci_lanes.json (Gate P jobs supplements and nightly-only); this script
# only selects the lane and runs them in order, stopping at the first failure.
# CRATES-CI-00 section 5 item 7 and section 15 0.1.31.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
lane="${RLVGL_COHORT_CHANNEL:-}"
if [[ -z "$lane" ]]; then
  if rustc -V | grep -q -- '-nightly'; then lane=nightly; else lane=stable; fi
fi
jobs=(--job supplements)
# Nightly-only units (formatting policy, compile-fail diagnostics, nightly docs)
# run only on a nightly toolchain.
if [[ "$lane" == nightly ]]; then jobs+=(--job nightly-only); fi
exec python3 scripts/ci_lanes.py run --workflow gate-p-shards.yml --channel "$lane" "${jobs[@]}" --fail-fast
