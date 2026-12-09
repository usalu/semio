#!/usr/bin/env bash
# 🌐 Build the browser core from its source snapshot, prove its Cargo closure against the snapshot blobs, then verify bindings, the bundle and the painted board.
# Usage: claude-browser-snapshot-chain.sh
set -u
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$ticket" rev-parse --show-toplevel)
cd "$root"
generated=$ticket/🗑️generated
build=$generated/claude-browser-snap-dec08.log
verify=$generated/claude-browser-snap-verify-dec08.log
core=$generated/current-wasm/t/wasm32-unknown-unknown/prototype/semio_hub_puzzle_component.wasm
echo "=== start $(date)" >> "$build"
"$ticket/claude-build-retry.sh" "$build" 5000 "$ticket/check-current-browser-core.py" || { echo "browser exit $?"; exit 1; }
echo "browser exit 0"
python3 "$ticket/audit-snapshot-closure.py" "$root/.cache/s/pb" "${core%.wasm}.d" || { echo "closure audit exit $?"; exit 1; }
for attempt in 1 2 3 4 5; do
  echo "attempt $attempt $(date +%T)" >> "$verify"
  "$ticket/claude-browser-bindgen-chain.sh" "$core" >> "$verify" 2>&1 && break
  echo "bindgen attempt $attempt failed"; [ "$attempt" -eq 5 ] && exit 1; sleep 120
done
echo "bindgen exit 0"
package=$(ls -td "$generated"/browser-linked-*/package | head -1)
echo "package $package"
for attempt in 1 2 3; do
  "$ticket/claude-painted-board.sh" "$package" >> "$verify" 2>&1 && { echo "painted exit 0"; exit 0; }
  echo "painted attempt $attempt failed"; sleep 120
done
exit 1
