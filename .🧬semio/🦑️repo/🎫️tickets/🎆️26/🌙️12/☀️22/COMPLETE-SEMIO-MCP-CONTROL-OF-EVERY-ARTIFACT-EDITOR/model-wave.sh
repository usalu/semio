#!/bin/sh
# 🌊️ Builds the local model of every editor plugin in the order that shares the most units, one queue turn per plugin so other builds can go in between: sh model-wave.sh [plugin …]
# The coordinator gives the start signal; nothing is waited for.
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"
B="$PWD/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun"
mkdir -p "$T/🗑️generated/editors"
order="$*"
if [ -z "$order" ]; then
  "$B" "$T/native-models.mjs" units || echo "some unit graphs failed"
  order="$("$B" "$T/native-models.mjs" estimate | sed -n 's/^ *[0-9]* \([a-z0-9-]*\): .*/\1/p' | tr '\n' ' ')"
fi
[ -n "$order" ] || { echo "stopped: no plugin order"; exit 1; }
for plugin in $order; do
  NATIVE_NEXT=3 NATIVE_MEMORY="${NATIVE_MEMORY:-2600}" sh "$T/editors-queue.sh" wave "model:$plugin"
done
