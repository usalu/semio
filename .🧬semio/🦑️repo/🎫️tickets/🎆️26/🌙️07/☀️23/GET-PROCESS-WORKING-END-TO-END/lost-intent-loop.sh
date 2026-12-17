#!/bin/zsh
# loops cycles every 10 min; exits (to notify) on conflicts/token-merged, repo-tool failure, missing exports, queue < 5000, or after 4 h
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"
end=$(( $(date +%s) + ${1:-14400} ))
while [ $(date +%s) -lt $end ]; do
  sleep 600
  out=$("$T/lost-intent-cycle.sh" 2>&1); echo "=== $(date +%H:%M)" >> "$T/🗑️generated/loop.log"; echo "$out" >> "$T/🗑️generated/loop.log"
  if echo "$out" | grep -aqE "conflict|token-merged|rc=[1-9]|lines: [1-9]"; then echo "$out"; exit 0; fi
  inc=$(echo "$out" | grep -ao "queued: [0-9]*" | grep -o "[0-9]*"); [ -n "$inc" ] && [ "$inc" -lt 5000 ] && { echo "queue drained: $inc"; echo "$out"; exit 0; }
done
echo "4h elapsed"
