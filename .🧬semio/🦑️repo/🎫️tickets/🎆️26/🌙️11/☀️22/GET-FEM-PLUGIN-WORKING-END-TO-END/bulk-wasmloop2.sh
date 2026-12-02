#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/bulk"
for i in $(seq 1 30); do
  "$D/bulk-wasmcheck.sh" "$G/wasm6.log"
  if grep -qE "failed to load|failed to get|os error 1224"\|failed to get" "$G/wasm6.log"; then sleep 90; else break; fi
done
