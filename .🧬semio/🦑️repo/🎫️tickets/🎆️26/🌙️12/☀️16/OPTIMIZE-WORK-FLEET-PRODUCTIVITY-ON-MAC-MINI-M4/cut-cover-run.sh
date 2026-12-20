#!/bin/bash
# 🧾️ Covers others' closure edits between the green rerun and the cut: CLI check, the owning Rust crates and the touched JS tests.
cd /Users/ueli/Documents/semio || exit 1
export RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check
B=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
L=${1:-/tmp/cut-cover}; mkdir -p "$L"
timeout 2400 cargo check --locked --offline -p semio-framework-repo-cli --lib --bins > "$L/cli.log" 2>&1; echo "$(date +%T) cli check rc=$?"
for p in semio-framework-capacity-schema semio-framework-capacity-ledger semio-framework-replica-journal semio-framework-replica-supervisor semio-framework-replica-daemon semio-framework-repo-command-build; do
  timeout 3000 cargo test --locked --offline --no-fail-fast -p $p > "$L/$p.log" 2>&1; rc=$?
  echo "$(date +%T) cargo $p rc=$rc $(grep -E '^test result' "$L/$p.log" | awk '{p+=$4;f+=$6} END {print p" pass "f" fail"}') $(grep -E '^test .* FAILED$|^error' "$L/$p.log" | head -3 | cut -c1-140 | tr '\n' ' ')"
done
M=🧰️framework/🛍️products/🦑️repo/🔨️modules
for f in "$M/🤝️shared-worktree/📒️journal/🧪️tests/🟦️.ts" "$M/📚️library/🏗️build/🧾️store-receipt/🧪️tests/schema-keys.test.ts" "$M/📚️library/🏗️build/📖️texts/🧪️tests/progress-bundle.test.ts" "$M/📚️library/🏗️build/🏛️sealed/🧪️tests/🚦️trampoline/🟦️.ts"; do
  timeout -s KILL 900 $B test --timeout 120000 "./$f" > "$L/bun.log" 2>&1 </dev/null; echo "$(date +%T) bun ${f##*/🔨️modules/} rc=$? $(grep -E '^ *[0-9]+ (pass|fail)' "$L/bun.log" | tr -s ' \n' ' ') $(grep -E '^\(fail\)' "$L/bun.log" | head -2 | cut -c1-120 | tr '\n' ' ')"
done
echo "$(date +%T) done"
