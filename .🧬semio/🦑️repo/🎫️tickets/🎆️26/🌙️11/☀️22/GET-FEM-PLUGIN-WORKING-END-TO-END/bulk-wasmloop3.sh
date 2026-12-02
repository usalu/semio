#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/bulk"
for i in $(seq 1 40); do
  "$D/bulk-wasmcheck.sh" "$G/wasm7.log"
  if grep -qE "failed to load|failed to get|os error 1224" "$G/wasm7.log"; then sleep 60; else break; fi
done
