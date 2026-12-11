#!/bin/bash
# usage: verify-00.sh <case...>: one repo test-file at a time (capacity gate on); appends "case | verdict" lines to generated/contract-wave-00/verdicts.txt
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
G="$K/🗑️generated/contract-wave-00"
cd /Users/ueli/Documents/semio
for c in "$@"; do
  for n in 1 2 3; do
    repo test-file "🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/$c/🥒️.feature" > "$G/$c.log" 2>&1
    grep -q "ENOSPC\|no space left" "$G/$c.log" || break
    sleep 60
  done
  echo "$c | $(grep -E '^\[test\] level' "$G/$c.log" | tail -1 | cut -c8-160) | $(grep -E '^(PASSED|FAILED)' "$G/$c.log" | cut -c1-6) | $(grep -E '^\[test\] (parity failed|python oracle|no oracle|contract|.*breach)' "$G/$c.log" | head -3 | cut -c8-300 | tr '\n' ';')" >> "$G/verdicts.txt"
done
