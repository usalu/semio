#!/bin/bash
# 🧪️ Runs the neighbouring React cases one file at a time (the memory warden ends larger runs), each retried while it is terminated.
T="$(cd "$(dirname "$0")/../.." && pwd)"
cd "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/📦️packages/🟦️typescript"
for name in "$@"; do
  log="$T/🗑️generated/ui/test-$name.log"
  for attempt in 1 2 3 4 5; do
    node /Users/ueli/Documents/semio/node_modules/vitest/vitest.mjs run --maxWorkers=1 --configLoader native --config ../../🧪️tests/🎚️config/🟦️.ts "🧪️tests/$name" > "$log" 2>&1
    code=$?
    [ $code -ne 143 ] && break
    sleep 20
  done
  echo "$name $code $(grep -E '^ +Tests ' "$log" | tr -s ' ')"
done
