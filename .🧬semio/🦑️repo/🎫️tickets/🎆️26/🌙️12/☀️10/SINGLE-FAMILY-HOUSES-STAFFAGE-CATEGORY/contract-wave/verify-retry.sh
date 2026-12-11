#!/bin/bash
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
L="$K/🗑️generated/contract-wave-01"
cd /Users/ueli/Documents/semio
for c in "$@"; do
  for try in $(seq 1 30); do
    repo test-file "🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/$c/🥒️.feature" > "$L/$c.log" 2>&1
    grep -qE "^\[test\] level|breach\(es\)" "$L/$c.log" && break
    sleep 120
  done
  echo "$c :: $(grep -E '^\[test\] level|^test-file:' "$L/$c.log" | cut -c1-200 | tr '\n' ' ')" >> "$L/verdicts.txt"
done
echo DONE >> "$L/verdicts.txt"
