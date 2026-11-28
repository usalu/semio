#!/bin/zsh
# usage (cwd = checkout): prove.sh <jsonl> <budget-seconds> <files-list>   runs the proof test files on idle workers (parallel 2), retrying while no worker is idle
out=$1; budget=$2; list=$3
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
rm -f "$out"
for attempt in 1 2 3 4 5 6 7 8; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H184/offload-proof.ts" "$out" "$budget" 2 < "$list" > "$out.out" 2>&1
  [ "$(grep -c '"kind":"ran"' "$out")" -ge "$(wc -l < "$list")" ] && break
  sed -i '' '/"kind":"local"/d' "$out"; sleep 40
done
echo finished >> "$out.out"
