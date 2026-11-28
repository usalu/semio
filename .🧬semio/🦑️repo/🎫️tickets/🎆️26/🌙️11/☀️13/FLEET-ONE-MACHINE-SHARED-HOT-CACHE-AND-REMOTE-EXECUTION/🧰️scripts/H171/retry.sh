#!/bin/zsh
# usage: retry.sh <list> <out.jsonl> <rounds> <parallel>
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
cd /Users/ueli/Documents/semio || exit 1
for i in $(seq 1 $3); do
  BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 nice -n 10 bun "$G/🧰️scripts/H159/offload.ts" "$2" 600 "$4" < "$1" > /dev/null 2>&1
  done_n=$(grep -c '"kind":"ran"' "$2" 2>/dev/null); want=$(grep -c . "$1")
  [ "${done_n:-0}" -ge "$want" ] && break
  sleep 40
done
echo finished > "$2.done"
