#!/bin/sh
# 📏️ The note loads alone, one row per edit count, with the built gateway: sh measure-loads.sh <model manifest> <out name> <edits…>.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; G="$T/🗑️generated/measure/$2"; mkdir -p "$G"
export SOAK_MODELS="$1" SOAK_CATALOG="$PWD/.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" SEMIO_LOAD_TRACE=1 SEMIO_GUEST_PROFILE=1; shift 2
for edits in "$@"; do
  python3 "$T/runtime-soak/cut-log.py" "$T/cancel-wedge/workspace-semio/events.semio" $((edits + 1)) "$G/cut$edits"
  answer="$(node "$T/load-series/open.mjs" "$G/cut$edits" "$G/open$edits" "$PWD/.cache/native-mcp/gateway-built" 2>&1 | grep '^history_get')"
  echo "load edits=$edits $answer $(python3 "$T/load-series/summary.py" "$G/open$edits/server.log") load-average $(uptime | sed 's/.*averages: //')" | tee -a "$G/table.txt"
done
