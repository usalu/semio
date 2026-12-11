#!/bin/bash
# usage: run-case-ae.sh <case folder name>: runs repo test-file for the case, retries ENOSPC after a minute (3 times), logs to generated/contract-wave-00/<name>.log, prints the verdict lines
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
cd /Users/ueli/Documents/semio
for n in 1 2 3 4; do
  SEMIO_HOST_CAPACITY=off repo test-file "🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/$1/🥒️.feature" > "$K/🗑️generated/contract-wave-00/$1.log" 2>&1
  grep -q "ENOSPC\|ensurepip\|no-idle-machine" "$K/🗑️generated/contract-wave-00/$1.log" || break
  sleep 60
done
grep -E "^(PASSED|FAILED)|\[test\]|test-file:|breach|error:" "$K/🗑️generated/contract-wave-00/$1.log" | cut -c1-400 | head -30
