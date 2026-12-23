#!/bin/sh
# 🧺️ Builds the local models of seven editor plugins for set 1 (app channel 26), one queue turn each: sh sample-wave.sh [pid of a draw turn that is already queued]
# draw comes from the build copy (skipped when the copy no longer speaks channel 26); all others from the frozen source of set 1, one plugin per turn, skipping a turn under 9 GB of free disk (native-models.mjs removes each plugin's own units and component once its model verifies).
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; E="$T/🗑️generated/editors"; mkdir -p "$E"
channel='.cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🦀️.rs'
frozen="$PWD/.cache/native-mcp/sets/1/src"
report() { echo "$1: $(tail -1 "$E/model-$1-sample.log"), $2 s with the wait for the turn"; echo "$1" >> "$E/sample-built.txt"; }
plugins="draw flow wfc cad forms block stdio-media"
if [ -n "$1" ]; then
  started=$(date +%s); while kill -0 "$1" 2>/dev/null; do sleep 20; done; report draw $(( $(date +%s) - started ))
  plugins="flow wfc cad forms block stdio-media"
fi
export
for plugin in $plugins; do
  again=""; [ "$plugin" != stdio-media ] || again=--again
  free=$(df -k /System/Volumes/Data 2>/dev/null | awk 'NR==2 {print int($4/1048576)}'); [ -n "$free" ] || free=$(df -k . | awk 'NR==2 {print int($4/1048576)}')
  if [ "$free" -lt 9 ]; then echo "skipped $plugin: $free GiB free, under 9"; continue; fi
  started=$(date +%s)
  case "$plugin" in
    draw)
      grep -q '^pub const CHANNEL_VERSION: u32 = 26;' "$channel" || { echo "skipped $plugin: the copy left app channel 26"; continue; }
      AGAIN="$again" MODEL_FLOOR_GIB=9 NATIVE_NEXT=2 NATIVE_MEMORY="${NATIVE_MEMORY:-2600}" sh "$T/editors-queue.sh" sample "model:$plugin";;
    *)
      MODEL_SOURCE="$frozen" MODEL_FLOOR_GIB=9 AGAIN="$again" NATIVE_NEXT=4 NATIVE_MEMORY="${NATIVE_MEMORY:-2600}" sh "$T/editors-queue.sh" sample "model:$plugin";;
  esac
  report "$plugin" $(( $(date +%s) - started ))
done
