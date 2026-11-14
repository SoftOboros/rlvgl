#!/usr/bin/env bash
# scripts/pre-commit.sh - Full local pre-commit gate (Gate P precommit shard).
# The commands live in scripts/ci_lanes.json (Gate P jobs precommit and nightly-only); this script
# only selects the lane and runs them in order, stopping at the first failure.
# CRATES-CI-00 section 5 item 7 and section 15 0.1.31.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
if [[ -d "$HOME/.local/rlottie/lib" ]]; then
  export DYLD_LIBRARY_PATH="$HOME/.local/rlottie/lib${DYLD_LIBRARY_PATH:+:$DYLD_LIBRARY_PATH}"
fi
lane="${RLVGL_COHORT_CHANNEL:-}"
if [[ -z "$lane" ]]; then
  if rustc -V | grep -q -- '-nightly'; then lane=nightly; else lane=stable; fi
fi
jobs=(--job precommit)
# Nightly-only units (formatting policy, compile-fail diagnostics, nightly docs)
# run only on a nightly toolchain.
if [[ "$lane" == nightly ]]; then jobs+=(--job nightly-only); fi
exec python3 scripts/ci_lanes.py run --workflow gate-p-shards.yml --channel "$lane" "${jobs[@]}" --fail-fast
