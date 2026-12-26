#!/bin/sh
# ⏲️ The en1990 print of the new gateway run on the efficiency cores, so that its real computing outlasts the codec deadline (150 s): it must end on
# the budget soon after it, and the next call must work. Nothing is paused.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; N="$PWD/.cache/native-mcp"; G="$T/🗑️generated/measure/compare"
# 🔋️ Busy loops in the same background class share the efficiency cores only, so the print takes more than the 600 s of the job class.
hogs=""; for i in $(seq 1 $(( $(sysctl -n hw.perflevel1.logicalcpu) * ${HOGS:-2} ))); do taskpolicy -b yes > /dev/null & hogs="$hogs $!"; done
trap 'kill $hogs 2>/dev/null' EXIT INT TERM
( while :; do P="$(ps -axo pid=,command= | grep ' stdio ' | grep 'en1990-new-over/space' | grep -v grep | awk '{print $1}' | head -1)"; [ -n "$P" ] && { taskpolicy -b -p "$P"; echo "background $P"; break; }; sleep 1; done ) &
COMPARE_SHORT=1 timeout 1500 node "$T/codec-compare.mjs" "$G/en1990-new-over" "$N/gateway-final-trace" "$N/sets/2/catalog" "$N/local-models/norm-eurocode/location.local-test.json" 's.norm-eurocode.en1990@1/*#editor' 2>&1 | tail -10 | cut -c1-500
