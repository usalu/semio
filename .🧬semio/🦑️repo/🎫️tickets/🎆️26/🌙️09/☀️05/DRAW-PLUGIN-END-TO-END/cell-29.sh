#!/bin/sh
# 🔬️ Runs ONE blank-switch cell against the served Draw URL and prints its verdict plus the served core hash.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
URL="${1%/}/"
CORE=$(curl -s --max-time 180 "${URL}%F0%9F%94%8C%EF%B8%8Fplugin-modules/%F0%9F%96%8D%EF%B8%8Fdraw/semio_hub_draw_component.core.wasm" | shasum -a 256 | cut -d' ' -f1)
echo "served core $CORE"
rm -rf "$G/m-cell-1"
PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" PANELS="${PANELS:-artifact,select,inspection,catalogue,artifact2}" NONOTE=0 DUMP_CONSOLE=1 IGNORE_ERRORS=1 repo tools exec --light bun -- "$T/probe-blank-switch.mjs" --serve "$URL" --locale en --output "$G/m-cell-1" > "$G/m-cell-1.log" 2>&1
grep -h 'OK blank\|STALL\|VOID' "$G/m-cell-1.log" | head -3
tail -3 "$G/m-cell-1.log" | cut -c1-300
