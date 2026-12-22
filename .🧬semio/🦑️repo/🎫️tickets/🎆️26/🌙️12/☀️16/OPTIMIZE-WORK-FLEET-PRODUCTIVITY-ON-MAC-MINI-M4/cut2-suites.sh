#!/bin/bash
# 🧪️ Daemon, engine and lock suites on the live state taken for the second cut, plus the CLI check.
cd /Users/ueli/Documents/semio || exit 1
export RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check
L=${1:-/tmp/cut2}; mkdir -p "$L"
timeout 2400 cargo check --locked --offline -p semio-framework-repo-cli --lib --bins > "$L/cli.log" 2>&1; echo "$(date +%T) cli check rc=$?"
for p in semio-framework-replica-daemon semio-framework-replica-lock semio-framework-replica-engine; do
 timeout 3000 cargo test --locked --offline --no-fail-fast -p $p > "$L/$p.log" 2>&1; rc=$?
 echo "$(date +%T) cargo $p rc=$rc $(grep -E '^test result' "$L/$p.log" | awk '{p+=$4;f+=$6} END {print p" pass "f" fail"}') $(grep -E '^test .* FAILED$|^error' "$L/$p.log" | head -4 | cut -c1-140 | tr '\n' ' ')"
done
echo "$(date +%T) done"
