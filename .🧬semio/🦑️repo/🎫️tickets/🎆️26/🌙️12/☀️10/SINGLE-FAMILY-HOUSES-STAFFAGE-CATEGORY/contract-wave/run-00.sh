#!/bin/bash
K="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY"
cd /Users/ueli/Documents/semio
repo test-file "🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/$1/🥒️.feature" > "$K/🗑️generated/contract-wave-00/$1.log" 2>&1
grep -E "^(PASSED|FAILED)|\[test\]|test-file:|error:|ENOSPC" "$K/🗑️generated/contract-wave-00/$1.log" | cut -c1-500
