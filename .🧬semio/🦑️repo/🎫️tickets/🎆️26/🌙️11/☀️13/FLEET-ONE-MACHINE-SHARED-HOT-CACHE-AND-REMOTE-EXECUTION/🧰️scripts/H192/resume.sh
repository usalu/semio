#!/bin/zsh
# usage (cwd = checkout): resume.sh <jsonl> <budget-seconds> <parallel> <files-list>   runs the files of the list that have no finished row yet, retrying while no worker is idle; keeps the finished rows
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out=$1; budget=$2; parallel=$3; list=$4
sed -i '' '/"kind":"local"/d' "$out" 2>/dev/null
for attempt in {1..30}; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H192/offload-proof.ts" "$out" "$budget" "$parallel" < "$list" > "$out.out" 2>&1
  sed -i '' '/"kind":"local"/d' "$out"
  [ "$(grep -c '"kind":"ran"' "$out")" -ge "$(grep -c . "$list")" ] && break
  sleep 30
done
echo finished > "$out.done"
