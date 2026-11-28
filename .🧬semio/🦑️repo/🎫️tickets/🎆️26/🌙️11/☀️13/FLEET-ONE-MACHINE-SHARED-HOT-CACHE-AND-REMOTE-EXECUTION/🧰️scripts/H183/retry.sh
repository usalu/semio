#!/bin/zsh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G="$T/wave-1127/🗑️generated/H183"
rm -f "$G/out.jsonl"
for attempt in 1 2 3 4 5 6 7 8 9 10; do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 bun "$T/🧰️scripts/H155/offload-proof.ts" "$G/out.jsonl" 900 2 < "$G/files.txt" > "$G/out.txt" 2>&1
  [ "$(grep -c '"kind":"ran"' "$G/out.jsonl" 2>/dev/null)" -ge 2 ] && break
  sed -i '' '/"kind":"local"/d' "$G/out.jsonl" 2>/dev/null; echo "attempt $attempt" >> "$G/attempts.txt"; sleep 60
done
echo finished >> "$G/attempts.txt"
