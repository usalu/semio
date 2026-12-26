#!/bin/sh
# ⏸️ The new gateway's print of en1990 stopped in the middle of its codec call until past the deadline: it must end on its budget, and the next call work.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; N="$PWD/.cache/native-mcp"; G="$T/🗑️generated/measure/compare"
COMPARE_SHORT=1 COMPARE_PAUSE=170000 COMPARE_PAUSE_AT=50000 timeout 900 node "$T/codec-compare.mjs" "$G/en1990-new-pause" "$N/gateway-final-trace" "$N/sets/2/catalog" "$N/local-models/norm-eurocode/location.local-test.json" 's.norm-eurocode.en1990@1/*#editor' 2>&1 | tail -10 | cut -c1-400
