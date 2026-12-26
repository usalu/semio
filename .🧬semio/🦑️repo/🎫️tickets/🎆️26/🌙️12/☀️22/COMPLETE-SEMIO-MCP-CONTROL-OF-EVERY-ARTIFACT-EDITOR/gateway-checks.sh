#!/bin/sh
# 🩺️ Before the gateway relink, inside the held turn: the touched host crates (with tests) and the guest host's root law.
# Logs: 🗑️generated/integration/gateway-check.log, wake-root-law.log. Exit code gates the relink.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; O="$T/🗑️generated/integration"
NATIVE_FIRST=1 sh "$T/native-cargo.sh" check --offline --keep-going --tests --message-format=short -p semio-os-mcp -p semio-os-mcp-folder-pair -p semio-os-mcp-guest-document-codec -p semio-plugin-host-wake-root >"$O/gateway-check.log" 2>&1; checked=$?
echo "check exit $checked"; grep -E ":[0-9]+: error|^error" "$O/gateway-check.log" | head -12
NATIVE_FIRST=1 sh "$T/native-cargo.sh" test --offline --no-fail-fast -p semio-plugin-host-wake --test original_host_root original_host_root_renews >"$O/wake-root-law.log" 2>&1; law=$?
echo "wake-root law exit $law"; grep -E "^test |panicked|^error" "$O/wake-root-law.log" | head -8
exit "$checked"
