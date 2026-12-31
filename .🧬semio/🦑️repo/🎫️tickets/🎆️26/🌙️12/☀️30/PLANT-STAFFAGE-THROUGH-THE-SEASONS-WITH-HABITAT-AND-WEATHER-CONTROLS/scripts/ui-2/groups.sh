#!/bin/bash
# 🧪️ Runs one React case in name groups, for a case that the memory warden never lets finish whole. Usage: groups.sh <case> <name pattern> …
T="$(cd "$(dirname "$0")/../.." && pwd)"; out="$T/🗑️generated/ui-2"; mkdir -p "$out"
cd "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/📦️packages/🟦️typescript"
case_name="$1"; shift
for pattern in "$@"; do
  log="$out/$case_name-group.log"
  for attempt in 1 2 3 4; do
    while [ "$(sysctl -n kern.memorystatus_vm_pressure_level)" != "1" ]; do sleep 10; done
    node /Users/ueli/Documents/semio/node_modules/vitest/vitest.mjs run --maxWorkers=1 --configLoader native --config ../../🧪️tests/🎚️config/🟦️.ts "🧪️tests/$case_name/" -t "$pattern" > "$log" 2>&1
    code=$?
    [ $code -ne 143 ] && [ $code -ne 137 ] && break
    sleep 30
  done
  echo "$case_name [$pattern] exit=$code $(grep -E '^ +Tests ' "$log" | tr -s ' ')" >> "$out/status.txt"
  [ $code -ne 0 ] && [ $code -ne 143 ] && cp "$log" "$out/$case_name-${#pattern}.log"
done
echo ALLDONE >> "$out/status.txt"
