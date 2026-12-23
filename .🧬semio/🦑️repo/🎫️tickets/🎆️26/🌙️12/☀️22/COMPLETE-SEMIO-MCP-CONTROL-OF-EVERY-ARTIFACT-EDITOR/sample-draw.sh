#!/bin/sh
# 🖍️ Builds the draw model again from the frozen source of set 1, after sample-wave.sh has ended: sh sample-draw.sh <pid of the wave>
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; E="$T/🗑️generated/editors"
while kill -0 "$1" 2>/dev/null; do sleep 30; done
MODEL_SOURCE="$PWD/.cache/native-mcp/sets/1/src" MODEL_FLOOR_GIB=9 NATIVE_NEXT=4 NATIVE_MEMORY="${NATIVE_MEMORY:-2600}" sh "$T/editors-queue.sh" sample model:draw
echo "draw again: $(tail -1 "$E/model-draw-sample.log")"
