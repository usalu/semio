#!/bin/bash
# 🔁️ run.sh <asset> [out.json]: writes the season of a plant of m01 directly (about 0.5 to 5 s of CPU and 230 to 330 MB, the wood is kept between runs), up to five tries (long processes are sometimes terminated on the shared machine); output in 🗑️generated/m01/<asset>.out.txt.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"; G="$T/🗑️generated/m01"; mkdir -p "$G"
asset="$1"; shift
for try in 1 2 3 4 5; do
  S=$(date +%s); node "$T/scripts/m01/$asset.ts" "$@" > "$G/$asset.out.txt" 2> "$G/$asset.err.txt"; e=$?
  echo "exit $e after $(( $(date +%s)-S )) s"; cut -c1-700 "$G/$asset.err.txt" | tail -6
  [ $e = 0 ] && break; sleep 1
done
cut -c1-1700 "$G/$asset.out.txt" | tail -8
