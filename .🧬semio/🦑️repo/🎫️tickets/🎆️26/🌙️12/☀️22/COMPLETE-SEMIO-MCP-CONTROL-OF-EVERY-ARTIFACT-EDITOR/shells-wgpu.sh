#!/bin/sh
# 🧊️ Builds the native wgpu shell with the agent bridge (one build turn), then runs the `ui_command` checks against it with the
# gateway, catalog and note plugin of a taken set (outside the turn; opens one window): sh shells-wgpu.sh [set number]
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; L="$PWD/$T/🗑️generated/shells"
S="$PWD/.cache/native-mcp/sets/${1:-2}"; [ -x "$S/gateway" ] || { echo "error: $S is not taken"; exit 1; }
mkdir -p "$L"; rm -f "$L/native-build.exit" "$L/offer-test.exit"
NATIVE_FIRST=1 sh "$T/native-cargo.sh" --hold sh "$T/shells-native-bridge.sh"
[ "$(cat "$L/native-build.exit" 2>/dev/null)" = 0 ] || { echo "error: the native shell did not build; see $L/native-build.log"; exit 1; }
N="$(ls -d "$HOME"/.local/share/semio/node/*/bin/node | head -1)"
SEMIO_SET="$S" SEMIO_WGPU_BINARY="$PWD/.cache/native-mcp/t/live/semio-wgpu-native" SEMIO_LIVE_FOLDER="$L/wgpu-$(date +%H%M%S)" "$N" "$T/ui-live-wgpu.mjs"
