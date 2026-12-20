#!/usr/bin/env bash
# usage: crate-split-tests.sh <label> ; runs the facade test targets one by one and counts results
cd "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧵️job/⏱️context/📦️packages/🦀️rust" || exit 1
export RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check
OUT="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️16/OPTIMIZE-WORK-FLEET-PRODUCTIVITY-ON-MAC-MINI-M4/🗑️generated/$1"
mkdir -p "$OUT"
for t in lib original-native-receiving-context original-payload-authority-work original-source-close-work original-return-and-retirement-contracts original-native-parent-retirement original_source_dispatch original-native-targeted-retirement original-native-pair-slot original-effect-provider original-park-state original-turn-reserve original_source_resident_birth original-source-return-place original-native-progress; do
  if [ "$t" = lib ]; then a="--lib"; else a="--test $t --features testkit"; fi
  timeout -s KILL 2400 cargo test --offline $a > "$OUT/$t.log" 2>&1
  echo "$t: $(grep -h '^test result' "$OUT/$t.log" | tr '\n' ' ') $(grep -c '^error' "$OUT/$t.log") errors"
done
