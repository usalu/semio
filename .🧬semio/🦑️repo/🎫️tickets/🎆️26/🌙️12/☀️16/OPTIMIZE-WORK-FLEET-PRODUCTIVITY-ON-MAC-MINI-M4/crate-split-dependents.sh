#!/usr/bin/env bash
# usage: crate-split-dependents.sh <mode: check|test> <label>; runs cargo check --tests or cargo test for the crate and its direct dependents
M="$1"; L="$2"
R="/Users/ueli/Documents/semio/🧰️framework/🔨️modules"
OUT="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️16/OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/🗑️generated/$L"
mkdir -p "$OUT"
export RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check
for d in "🧵️job/⏱️context/📒️ledger" "🧵️job/⏱️context/🧱️step" "🧵️job/⏱️context" "📡️replication/🎮️mutation/🧳️retained" "📡️replication/🔗️causal/🔀️transition" "🧵️job/⏱️context/⏸️park" "🧵️job/⏱️context/📸️capture" "🧵️job/⏱️context/🛫️encoding" "🧵️job/⏱️context/🧪️testing/🎟️caller" "🧵️job/⚠️failure" "🧵️job" "🧵️job/📬️outcome/⏸️continuation" "🧵️job/🛬️receiving/🎟️native-turn" "🧵️job/🛬️receiving" "../🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item"; do
  dir="$R/$d/📦️packages/🦀️rust"; [ -d "$dir" ] || dir="$R/$d"
  name=$(echo "$d" | tr '/' '_' | tr -cd '[:alnum:]_')
  cd "$dir" || continue
  if [ "$M" = check ]; then timeout -s KILL 2400 cargo check --tests --offline > "$OUT/$name.log" 2>&1; else timeout -s KILL 2400 cargo test --offline --no-fail-fast > "$OUT/$name.log" 2>&1; fi
  echo "$d: rc=$? $(grep -c '^error' "$OUT/$name.log") errors; $(grep -h '^test result' "$OUT/$name.log" | awk '{p+=$4;f+=$6} END{print p" passed "f" failed"}')"
done
