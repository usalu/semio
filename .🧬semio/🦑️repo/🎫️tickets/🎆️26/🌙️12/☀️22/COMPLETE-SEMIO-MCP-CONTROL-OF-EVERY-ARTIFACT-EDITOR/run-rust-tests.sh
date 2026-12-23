#!/bin/sh
# 🧪️ Runs rust-tests.txt one crate at a time: sh run-rust-tests.sh <round> [filter]. Results: 🗑️generated/shared/tests-<round>/results.txt
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"
O="$T/🗑️generated/shared/tests-$1"; mkdir -p "$O"; export SEMIO_LANGUAGE=en
grep -E "${2:-.}" "$T/rust-tests.txt" | while IFS='|' read -r where crate args; do
  case $where in root) manifest=Cargo.toml ;; hub) manifest="🌎️hub/Cargo.toml" ;; s) manifest="✏️s/Cargo.toml" ;; esac
  repo cargo --store=shared --configuration=prototype -- test --no-fail-fast --jobs 3 --manifest-path "$manifest" -p "$crate" $args < /dev/null > "$O/$crate.log" 2>&1
  code=$?
  passed=$(grep -oE '^test result: .* [0-9]+ passed' "$O/$crate.log" | awk '{n+=$(NF-1)} END {print n+0}')
  failed=$(grep -oE '[0-9]+ failed' "$O/$crate.log" | awk '{n+=$1} END {print n+0}')
  echo "$(date +%H:%M:%S) $crate exit $code passed $passed failed $failed" >> "$O/results.txt"
done
echo "$(date +%H:%M:%S) all done" >> "$O/results.txt"
