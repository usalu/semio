#!/bin/sh
# Waits for the release Raster module and the end of its transpile, then runs release-chain.ts through the proof inside the bundle tree.
# Run from the live workspace root: sh <this file> <snapshot directory> <bundle tree>.
module=".cache/b/p/m/browser/release/modules/🖨️raster"
ticket=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
until [ -e "$module/🧾️receipt.json" ] && [ -e "$module/🧾️transpile.json" ] && [ -e "$module/🌉️bridge.js" ] && [ -e "$module/🛂️.descriptor.semio" ]; do sleep 10; done
sleep 30
while ps -axo command | grep -qE '[j]co transpile|[c]omponents describe raster|[m]aterializ.*raster'; do sleep 10; done
echo "module complete at $(date +%T), snapshot $1, tree $2"
RASTER_PROOF_TIME_SCALE=5 SEMIO_LANGUAGE=en exec "$bun" "$ticket/site/release-chain.ts" "--root=$2" "--inventory-source=$1"
