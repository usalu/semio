#!/bin/zsh
# usage (cwd = checkout): run.sh <name>   runs probe/p1.test.ts on an idle worker, output wave-1127/🗑️generated/H276/<name>.jsonl
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
out="$T/wave-1127/🗑️generated/H276/${1:?name}.jsonl"
for attempt in 1 2 3 4 5 6; do
  : > "$out"
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H155/offload-proof.ts" "$out" 240 1 < "$T/wave-1127/🗑️generated/H276/list.txt" > /dev/null 2>&1
  grep -q '"kind":"ran"' "$out" && break
  sleep 40
done
