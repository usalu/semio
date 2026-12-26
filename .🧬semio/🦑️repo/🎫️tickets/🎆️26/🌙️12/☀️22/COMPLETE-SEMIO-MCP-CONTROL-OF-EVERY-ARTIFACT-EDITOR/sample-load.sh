#!/bin/sh
# 🔬️ Samples the gateway twice while it loads a note: sh sample-load.sh <edits> <gateway> <models> <catalog> <out name> <first sample after s> <gap s>.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; G="$T/🗑️generated/measure/$5"; rm -rf "$G"; mkdir -p "$G"
python3 "$T/runtime-soak/cut-log.py" "$T/cancel-wedge/workspace-semio/events.semio" $(($1 + 1)) "$G/cut"
SOAK_MODELS="$3" SOAK_CATALOG="$4" SEMIO_LOAD_TRACE=1 OPEN_LIMIT_MS=900000 node "$T/load-series/open.mjs" "$G/cut" "$G/open" "$2" > "$G/answer.txt" 2>&1 &
load=$!
sleep "$6"; P="$(ps -axo pid=,command= | grep ' stdio ' | grep "$5/open/space" | grep -v grep | awk '{print $1}' | head -1)"
[ -n "$P" ] && sample "$P" ${SAMPLE_SECONDS:-10} -file "$G/s1.txt" > /dev/null 2>&1; sleep "$7"
kill -0 "$load" 2>/dev/null && [ -n "$P" ] && sample "$P" ${SAMPLE_SECONDS:-10} -file "$G/s2.txt" > /dev/null 2>&1
wait "$load"; grep '^history_get' "$G/answer.txt" | cut -c1-300; python3 "$T/load-series/summary.py" "$G/open/server.log"; uptime
