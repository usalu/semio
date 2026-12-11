#!/bin/bash
# usage: run-case.sh <case folder name> -> runs repo test-file, logs to generated/contract-wave-02/<name>.log, prints the verdict lines
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
cd /Users/ueli/Documents/semio
SEMIO_HOST_CAPACITY=off repo test-file "🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/$1/🥒️.feature" > "$K/🗑️generated/contract-wave-02/$1.log" 2>&1
grep -E "^(passed|failed|test-file:)|\[test\]" "$K/🗑️generated/contract-wave-02/$1.log" | cut -c1-300
