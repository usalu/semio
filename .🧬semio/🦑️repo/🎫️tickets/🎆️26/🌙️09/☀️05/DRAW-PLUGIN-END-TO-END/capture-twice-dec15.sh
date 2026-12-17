#!/bin/sh
# 🧪️ Two consecutive source-snapshot captures through a tiny typecheck; prints the capture and churn lines of each.
cd "$(dirname "$0")/../../../../../../.." || exit 1
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated"
for n in 1 2; do repo typecheck --local -- "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🪟️copy/🧪️tests/batch-files.test.ts" > "$G/capture-$n.log" 2>&1; echo "run $n exit $?"; grep -a "Recorded source digest\|changed on the live tree\|kept changing" "$G/capture-$n.log"; done
