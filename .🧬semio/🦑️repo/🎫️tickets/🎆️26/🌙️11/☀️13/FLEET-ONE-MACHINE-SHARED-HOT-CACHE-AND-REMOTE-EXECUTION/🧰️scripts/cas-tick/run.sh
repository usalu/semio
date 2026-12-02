#!/bin/zsh
# usage: run.sh   until H395 lands: every 10 min, collect unreferenced CAS blobs when the cas volume is >= 80 % full
cd /Users/ueli/Documents/semio
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🗑️generated/cas-tick.txt"
for i in $(seq 1 36); do
  u=$(df -P ~/.cache/semio/cas | awk 'NR==2{gsub("%","",$5);print $5}')
  if [ "$u" -ge 80 ]; then echo "$(date +%H:%M) used $u% -> gc" >> "$G"; repo cache cas gc --unreferenced --lang=en 2>&1 | grep -E "freed|Another" | tail -1 >> "$G"; fi
  sleep 600
done
