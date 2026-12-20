#!/usr/bin/env bash
# usage: repo-cli-split-verify.sh <check|test> <label> [crate dir relative to repo, default repo-cli]; writes cargo output to the generated folder
M="$1"; L="$2"; D="${3:-🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/📦️packages/🦀️rust}"
OUT="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️16/OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/🗑️generated"
mkdir -p "$OUT"; cd "/Users/ueli/Documents/semio/$D" || exit 1
export RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check
if [ "$M" = check ]; then timeout -s KILL 2400 cargo check --tests --offline > "$OUT/$L.log" 2>&1; else timeout -s KILL 2400 cargo test --offline --no-fail-fast > "$OUT/$L.log" 2>&1; fi
echo "rc=$?" >> "$OUT/$L.log"
