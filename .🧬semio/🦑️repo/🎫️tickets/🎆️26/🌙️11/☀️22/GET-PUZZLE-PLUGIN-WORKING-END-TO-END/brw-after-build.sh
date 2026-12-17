#!/usr/bin/env bash
# 🧪 Verify an already linked browser core: bindgen chain, then painted boards (retrying transient failures).
set -u
ticket=$(cd "$(dirname "$0")" && pwd)
cd "$(git -C "$ticket" rev-parse --show-toplevel)"
generated=$ticket/🗑️generated
core=$generated/current-wasm/t/wasm32-unknown-unknown/prototype/semio_hub_puzzle_component.wasm
verify=$generated/brw-verify.log
for attempt in 1 2 3 4 5; do
  echo "attempt $attempt $(date +%T)" >> "$verify"
  "$ticket/claude-browser-bindgen-chain.sh" "$core" >> "$verify" 2>&1 && break
  echo "bindgen attempt $attempt failed"; [ "$attempt" -eq 5 ] && exit 1; sleep 60
done
echo "bindgen exit 0"
package=$(ls -td "$generated"/browser-linked-*/package | head -1)
for attempt in 1 2 3; do
  "$ticket/claude-painted-board.sh" "$package" >> "$verify" 2>&1 && { echo "painted exit 0"; exit 0; }
  echo "painted attempt $attempt failed"; sleep 60
done
exit 1
