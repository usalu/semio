#!/bin/bash
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
cd /Users/ueli/Documents/semio
for c in "$@"; do
  repo test-file "🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/$c/🥒️.feature" > "$K/🗑️generated/contract-wave-01/$c.log" 2>&1
  echo "$c :: $(grep -E '^(PASSED|FAILED)|^test-file:|level=quick' "$K/🗑️generated/contract-wave-01/$c.log" | cut -c1-230 | tr '\n' ' ')" >> "$K/🗑️generated/contract-wave-01/verdicts.txt"
done
echo DONE >> "$K/🗑️generated/contract-wave-01/verdicts.txt"
