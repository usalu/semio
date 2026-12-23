#!/bin/sh
# 🧺️ Builds the local models of six very different editor plugins (and stdio-media again for the current guest), one queue turn each: sh sample-wave.sh
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; mkdir -p "$T/🗑️generated/editors"
for plugin in draw block flow forms wfc cad stdio-media; do
  again=""; [ "$plugin" != stdio-media ] || again=--again
  AGAIN="$again" NATIVE_NEXT=4 NATIVE_MEMORY="${NATIVE_MEMORY:-2600}" sh "$T/editors-queue.sh" sample "model:$plugin"
  echo "$plugin" >> "$T/🗑️generated/editors/sample-built.txt"
done
