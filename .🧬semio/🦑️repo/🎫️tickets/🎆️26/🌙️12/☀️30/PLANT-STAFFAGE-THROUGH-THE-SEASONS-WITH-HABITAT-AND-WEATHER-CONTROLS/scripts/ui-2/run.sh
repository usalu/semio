#!/bin/bash
# 🧪️ Type checks and React cases one process at a time, each started only while memory pressure is normal and repeated after a calm while the warden ends it. Usage: run.sh tsc-react | tsc-library | <case> …
T="$(cd "$(dirname "$0")/../.." && pwd)"; out="$T/🗑️generated/ui-2"; mkdir -p "$out"
S="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage"
TSC=/Users/ueli/Documents/semio/node_modules/typescript/bin/tsc
calm() { while [ "$(sysctl -n kern.memorystatus_vm_pressure_level)" != "1" ]; do sleep 10; done; }
for name in "$@"; do
  log="$out/$name.log"
  for attempt in 1 2 3 4 5 6; do
    calm
    case "$name" in
      tsc-react) (cd "$S/🎯️targets/⚛️react/📦️packages/🟦️typescript" && node --max-old-space-size=3072 $TSC -p tsconfig.json --noEmit --pretty false) > "$log" 2>&1;;
      tsc-library) (cd "$S/📦️packages/🟦️typescript" && node --max-old-space-size=3072 $TSC -p tsconfig.json --noEmit --pretty false) > "$log" 2>&1;;
      *) (cd "$S/🎯️targets/⚛️react/📦️packages/🟦️typescript" && node /Users/ueli/Documents/semio/node_modules/vitest/vitest.mjs run --maxWorkers=1 --configLoader native --config ../../🧪️tests/🎚️config/🟦️.ts "🧪️tests/$name/") > "$log" 2>&1;;
    esac
    code=$?
    [ $code -ne 143 ] && [ $code -ne 137 ] && break
    echo "$name stopped ($code), attempt $attempt" >> "$out/status.txt"
    sleep 30
  done
  echo "$name exit=$code errors=$(grep -c 'error TS' "$log") $(grep -E '^ +Tests ' "$log" | tr -s ' ')" >> "$out/status.txt"
done
echo ALLDONE >> "$out/status.txt"
