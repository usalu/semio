#!/bin/sh
# 🧭️ Runs the tools-keyboard journey (or its Escape probe via JOURNEY) for one locale against a served Draw URL.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G=$(ls -d "$T"/*generated)
L="$1"; URL="$2"; J="${3:-journey-tools-keyboard-28.mjs}"; OUT="$4"
export SEMIO_DEV_STALE_COMPONENT_POLICY=serve PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright"
repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- "$T/$J" "$L" "${URL}?plugin=draw" > "$G/$OUT" 2>&1
