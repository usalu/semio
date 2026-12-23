#!/bin/sh
# 🚪️ One queue turn: brings the gateway triage fixes into the build copy, then tests the packages they concern.
# Queue it as: NATIVE_NEXT=2 NATIVE_FIRST=1 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/gateway-share.sh"
cd /Users/ueli/Documents/semio || exit 1
T="$PWD/$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
python3 "$T/sync-mcp.py" || exit 1
(cd .cache/native-mcp/src && python3 "$T/share-fix.py") || exit 1
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
exec python3 "$T/test-each.py" gateway-share --limit=600 semio-os-mcp-bridge semio-os-mcp-plugin-runtime semio-os-mcp-process-arena semio-os-mcp semio-os-mcp-tools-gateway
