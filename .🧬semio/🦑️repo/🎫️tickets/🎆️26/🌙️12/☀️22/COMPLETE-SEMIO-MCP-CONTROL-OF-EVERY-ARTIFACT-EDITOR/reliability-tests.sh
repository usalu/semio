#!/bin/sh
# 🔁️ One queue turn that syncs the build copy and reruns the gateway packages that failed or did not compile on the reliability findings.
# Queue it as: NATIVE_FIRST=1 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold sh "$T/reliability-tests.sh"
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
python3 "$T/sync-mcp.py" || exit 1
export NATIVE_FIRST=1 NATIVE_MEMORY=2600
exec python3 "$T/test-each.py" reliability-tests --limit=600 semio-os-mcp-foundation semio-os-mcp-wire semio-os-mcp-schema semio-os-mcp-inference-hub semio-os-mcp-tools-inference semio-os-mcp-tools-gateway semio-os-mcp-workspace semio-os-mcp-dispatch semio-os-mcp semio-os-mcp-consent semio-os-mcp-http-transport semio-os-mcp-catalog
