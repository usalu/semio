#!/bin/bash
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; G="$T/wave-1127/🗑️generated/H200"
for round in $(seq 1 40); do
  bun "$T/🧰️scripts/H200/offload-proof.ts" "$G/out.jsonl" 600 2 < "$G/files.txt" >> "$G/run.log" 2>&1
  ran=$(grep -c '"kind":"ran"' "$G/out.jsonl" 2>/dev/null); [ "${ran:-0}" -ge 7 ] && break
  sleep 60
done
echo finished >> "$G/run.log"
