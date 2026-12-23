#!/bin/sh
# 🪜️ Opens the wedged note cut to each given edit count on set 1, one gateway process each: sh run.sh <edits> […]
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
B="$PWD/.cache/native-mcp/sets/1"; G="$T/🗑️generated/load-series"; mkdir -p "$G"
export SOAK_MODELS="$B/note/location.local-test.json" SOAK_CATALOG="$B/catalog" SEMIO_LOAD_TRACE=1 SEMIO_GUEST_PROFILE="${SEMIO_GUEST_PROFILE-1}"
[ -n "$SEMIO_GUEST_PROFILE" ] || unset SEMIO_GUEST_PROFILE
for edits in "$@"; do
  python3 "$T/runtime-soak/cut-log.py" "$T/cancel-wedge/workspace-semio/events.semio" $((edits + 1)) "$G/cut$edits"
  answer="$(node "$T/load-series/open.mjs" "$G/cut$edits" "$G/open$edits" "$B/gateway" 2>&1 | tail -1)"
  echo "edits=$edits $answer $(python3 "$T/load-series/summary.py" "$G/open$edits/server.log") load=$(uptime | sed 's/.*averages: //')"
done
