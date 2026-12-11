#!/bin/bash
# usage: run-case-02.sh <case-dir-name> ; retries a case while the shared 2 GiB test-output volume is full
cd /Users/ueli/Documents/semio
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
S="🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests"
for attempt in 1 2 3 4 5 6; do
  find .cache/b/o/m/tests/*/ -maxdepth 1 -mindepth 1 -type d -mmin +15 -exec rm -rf {} + 2>/dev/null
  SEMIO_HOST_CAPACITY=off repo test-file "$S/$1/🟦️.ts" > "$K/🗑️generated/contract-wave-02/$1.log" 2>&1
  grep -q "No space left\|ENOSPC" "$K/🗑️generated/contract-wave-02/$1.log" || break
  sleep 60
done
grep -E "^(passed|FAILED)|test-file:|no oracle result|error:" "$K/🗑️generated/contract-wave-02/$1.log" | cut -c1-400 > "$K/🗑️generated/contract-wave-02/$1.verdict"
echo done >> "$K/🗑️generated/contract-wave-02/$1.verdict"
