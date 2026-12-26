#!/bin/sh
# 🚪️ The gateway of the final build from the frozen view, --locked, into .cache/native-mcp/final-build/gateway: sh gateway-final.sh (after view-guard.py verify). Needs far more memory than this Mac gives at present.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; V="$PWD/.cache/live-tree/view"; O="$PWD/.cache/native-mcp/final-build"
python3 "$T/view-guard.py" check "$V" || exit 1
NATIVE_FIRST=1 NATIVE_SOURCE="$V" GATEWAY_OUT="$O/gateway" sh "$T/live-gateway.sh" --locked --config "build.build-dir=\"$PWD/.cache/native-mcp/b-view\""
