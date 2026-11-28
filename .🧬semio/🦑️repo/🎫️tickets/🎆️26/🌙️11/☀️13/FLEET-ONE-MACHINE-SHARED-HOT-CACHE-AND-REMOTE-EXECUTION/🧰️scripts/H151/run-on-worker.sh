#!/bin/bash
# H151: runs one proof test file on an idle fleet worker, retrying while no machine is idle. usage: run-on-worker.sh <file> <out.jsonl> <attempts> <file-ms>
cd /Users/ueli/Documents/semio || exit 2
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
for attempt in $(seq 1 "$3"); do
  rm -f "$2"
  echo "$1" | BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 PROOF_FILE_MS="$4" PROOF_OUTPUT_CHARS=300000 bun "$T/🧰️scripts/H151/offload-proof.ts" "$2" 3000 1 > "$2.out" 2>&1
  if grep -q '"kind":"ran"' "$2" 2>/dev/null; then echo "ran attempt $attempt" >> "$2.out"; exit 0; fi
  sleep 20
done
echo "gave up" >> "$2.out"
