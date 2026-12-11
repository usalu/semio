#!/bin/bash
# usage: run-case-00.sh <case folder name>: repo test-file, retries ENOSPC after 60 s (3x); logs to generated/contract-wave-00/<name>.log
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
cd /Users/ueli/Documents/semio
for n in 1 2 3 4; do
  SEMIO_HOST_CAPACITY=off repo test-file "🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/$1/🥒️.feature" > "$K/🗑️generated/contract-wave-00/$1.log" 2>&1
  grep -q "ENOSPC\|no space left" "$K/🗑️generated/contract-wave-00/$1.log" || break
  sleep 60
done
grep -E "^(PASSED|FAILED)|\[test\]|test-file:|error:" "$K/🗑️generated/contract-wave-00/$1.log" | cut -c1-500
