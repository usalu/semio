#!/bin/zsh
# usage (cwd = checkout): prove-list.sh <jsonl> <budget-seconds> <parallel> <list-file>   runs the listed proof test files (checkout-relative) on idle workers, retrying while no worker is idle
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; budget=$2; parallel=$3; list=$4
rm -f "$out"; sleep 90
for attempt in 1 2 3 4 5 6 7 8; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H192/offload-proof.ts" "$out" "$budget" "$parallel" < "$list" > "$out.out" 2>&1
  grep -q '"kind":"ran"' "$out" && break
  sed -i '' '/"kind":"local"/d' "$out"; sleep 45
done
echo finished > "$out.done"
