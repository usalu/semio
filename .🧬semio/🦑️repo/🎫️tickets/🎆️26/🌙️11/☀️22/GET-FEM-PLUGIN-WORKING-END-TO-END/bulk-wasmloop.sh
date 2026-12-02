#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/bulk"
for i in $(seq 1 40); do
  "$D/bulk-wasmcheck.sh" "$G/wasm4.log"
  if grep -q "failed to load manifest" "$G/wasm4.log"; then sleep 60; else break; fi
done
