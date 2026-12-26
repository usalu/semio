#!/bin/sh
# 🧺️ Starts batch-tests.py at the front of the queue as soon as the gateway round of live-next has the turn or has left the queue: sh batch-start.sh <pid of that round>
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR"
until [ "$(cat .cache/native-mcp/running 2>/dev/null)" = "$1" ] || [ ! -e ".cache/native-mcp/queue/0.0.$1" ]; do sleep 2; done
NATIVE_FIRST=1 NATIVE_NEXT=-1 NATIVE_HOLD_MEMORY=1536 exec sh "$T/native-cargo.sh" --hold python3 "$T/batch-tests.py"
