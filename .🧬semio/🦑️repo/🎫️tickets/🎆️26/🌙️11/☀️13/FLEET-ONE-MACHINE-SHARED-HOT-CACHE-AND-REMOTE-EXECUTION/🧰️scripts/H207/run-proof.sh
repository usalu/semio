#!/bin/zsh
# usage (cwd = checkout): run-proof.sh <files-list> <out.jsonl> <budget-seconds> <attempts>   runs proof test files on idle workers only (parallel 1); keeps every row
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
rm -f "$2"
for attempt in $(seq 1 $4); do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H155/offload-proof.ts" "$2.try" "$3" 1 < "$1" > "$2.out" 2>&1
  cat "$2.try" >> "$2.all"
  grep -q '"kind":"ran"' "$2.try" && { cp "$2.try" "$2"; rm -f "$2.try"; break; }
  rm -f "$2.try"; sleep 40
done
