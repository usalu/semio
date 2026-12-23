#!/bin/sh
# 🔬️ sh probe.sh '<steps json>': ui-probe.mjs against the React page on port 6080
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; A="$PWD/$T"; L="$A/🗑️generated/shells/live"
SEMIO_PROBE="$1" SEMIO_SHOTS="$L" SEMIO_PING_AFTER_FRAMES="${SEMIO_PING_AFTER_FRAMES-}" SEMIO_BROWSER_CHANNEL=chrome SEMIO_SHELL_URL=http://localhost:6080 SEMIO_LIVE_FOLDER="$L" SEMIO_GATEWAY="${SEMIO_GATEWAY:-.cache/native-mcp/t/debug/semio-os-mcp}" timeout 170 node "$A/ui-probe.mjs" 2>&1
