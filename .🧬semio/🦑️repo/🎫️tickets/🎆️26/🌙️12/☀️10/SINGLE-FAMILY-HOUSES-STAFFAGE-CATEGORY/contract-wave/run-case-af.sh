#!/bin/bash
# usage: run-case-af.sh <case>; retries ENOSPC once a minute up to 5 times
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
cd /Users/ueli/Documents/semio
for n in 1 2 3 4 5; do
  SEMIO_HOST_CAPACITY=off repo test-file "🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/$1/🥒️.feature" > "$K/🗑️generated/contract-wave-00/$1.log" 2>&1
  grep -q "ENOSPC\|no space left" "$K/🗑️generated/contract-wave-00/$1.log" || break
  sleep 60
done
grep -E "^(PASSED|FAILED)|\[test\]|^test-file:|error:" "$K/🗑️generated/contract-wave-00/$1.log" | cut -c1-400
