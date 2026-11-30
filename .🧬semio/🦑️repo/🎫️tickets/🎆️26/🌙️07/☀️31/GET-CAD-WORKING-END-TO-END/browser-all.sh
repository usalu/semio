#!/bin/sh
# 🧭️ Runs the io, panels and viewer journeys for one language each through browser-turn.sh, copying each result json to 🗑️generated/all-<journey>-<lang>.json.
# Usage: browser-all.sh en|de
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"; B="/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"; L=$1
cd /Users/ueli/Documents/semio
for j in io panels viewer; do
  JOURNEY=$j sh "$T/browser-turn.sh" "$B" "$T/cad-journey-$j.ts" $L > "$T/🗑️generated/all-$j-$L.txt" 2>&1
  cp "$T/🗑️generated/journey/cad-journey-$j.json" "$T/🗑️generated/all-$j-$L.json" 2>/dev/null
done
echo done > "$T/🗑️generated/all-$L.done"
