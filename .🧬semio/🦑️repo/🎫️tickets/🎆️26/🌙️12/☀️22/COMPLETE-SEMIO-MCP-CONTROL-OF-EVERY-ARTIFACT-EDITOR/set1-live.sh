#!/bin/sh
# 🥇️ The full harness on s.note.note against set 1 (gateway, catalog, note model), started once the runtime kill and soak run has ended, then the sample plugins: sh set1-live.sh
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; E="$T/🗑️generated/editors"; mkdir -p "$E"
while pgrep -f 'runtime-soak/after-gateway.sh' > /dev/null; do sleep 20; done
date '+started %H:%M:%S'
node "$T/all-editors.mjs" --gateway .cache/native-mcp/sets/1/gateway --catalog .cache/native-mcp/sets/1/catalog --models .cache/native-mcp/sets/1/note/location.local-test.json --timeout 300 s.note.note > "$E/live-note-set1.log" 2>&1
cp "$T/🗑️generated/G/live/s.note.note.json" "$E/note-set1.json"
date '+note done %H:%M:%S'
sh "$T/sample-live.sh"
