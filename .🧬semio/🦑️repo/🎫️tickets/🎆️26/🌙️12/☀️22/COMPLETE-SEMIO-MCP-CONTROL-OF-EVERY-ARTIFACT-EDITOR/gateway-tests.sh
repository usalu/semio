#!/bin/sh
# 🚪️ One queue turn: syncs the build copy, then tests the gateway and dispatch crates and, separately, the HTTP transport.
# Queue it as: NATIVE_FIRST=1 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/gateway-tests.sh"
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
python3 "$T/sync-mcp.py" || exit 1
sh "$T/mcp-tests.sh" gateway-tests -p semio-os-mcp -p semio-os-mcp-dispatch
sh "$T/mcp-tests.sh" gateway-transport-tests -p semio-os-mcp-http-transport
