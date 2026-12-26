#!/bin/sh
# 🔁️ Waits for one gateway of the plugin build and runs the succession proof on it: sh proof-when-built.sh <gateway name> [edits] [undo every]; result in 🗑️generated/runtime/proof-<name>.out
cd /Users/ueli/Documents/semio || exit 1
T="$PWD/$(ls -d .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; C="$PWD/.cache/native-mcp"; n="$1"
S="$T/🗑️generated/editors/wave-status.txt"
until grep -q "gateway $n: ok" "$S"; do grep -q "gateway $n: \(failed\|FAILED\|error\)" "$S" && { echo "gateway $n failed"; exit 1; }; sleep 20; done
export SOAK_MODELS="$C/sets/2/note/location.local-test.json" SOAK_CATALOG="$C/sets/2/catalog"
cd "$T" && exec "$(ls -d "$HOME"/.local/share/semio/node/*/bin/node | head -1)" runtime-soak/succession-proof.mjs "$T/🗑️generated/runtime/proof-$n" "$C/gateway-$n" "${2:-40}" "${3:-100}"
