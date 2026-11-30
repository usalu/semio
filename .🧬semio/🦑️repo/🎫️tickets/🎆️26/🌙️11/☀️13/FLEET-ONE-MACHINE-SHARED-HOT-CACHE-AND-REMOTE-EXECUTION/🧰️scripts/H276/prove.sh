#!/bin/zsh
# usage (cwd = checkout): prove.sh <name> <parallel>   runs the tests listed in wave-1127/🗑️generated/H276/tests.txt on idle workers, retrying while none is idle
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
L="$T/wave-1127/🗑️generated/H276"
for attempt in 1 2 3 4 5; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H155/offload-proof.ts" "$L/$1.jsonl" 600 "${2:-2}" < "$L/tests.txt" > "$L/$1.out" 2>&1
  sed -i '' '/"kind":"local"/d' "$L/$1.jsonl" 2>/dev/null
  [ "$(grep -c '"kind":"ran"' "$L/$1.jsonl" 2>/dev/null)" -ge "$(wc -l < "$L/tests.txt")" ] && break
  sleep 45
done
