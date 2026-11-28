#!/bin/zsh
# usage (cwd = checkout): run-proof.sh <jsonl> <budget-seconds> <files-list>   runs the listed proof test files on idle workers, retrying while no worker is idle
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; budget=$2; list=$3; rm -f "$out"
for attempt in 1 2 3 4 5 6 7 8 9 10; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H186/offload-proof.ts" "$out" "$budget" 1 < "$list" > "$out.out" 2>&1
  grep -q '"kind":"ran"' "$out" && break
  sed -i '' '/"kind":"local"/d' "$out"; sleep 40
done
echo finished > "$out.done"
