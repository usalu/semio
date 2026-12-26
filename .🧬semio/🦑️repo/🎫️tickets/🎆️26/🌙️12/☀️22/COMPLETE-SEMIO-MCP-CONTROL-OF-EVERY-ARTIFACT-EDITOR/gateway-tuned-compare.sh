#!/bin/sh
# ⚖️ One comparison for the gateway-tuned experiment, profiler off: the loads of a note with 0, 1 and 7 edits and the verbs
# (action_prepare among them) on the corrected gateway, then on the tuned one: sh gateway-tuned-compare.sh [before] [after]
# Both must come from the same source. Writes 🗑️generated/measure/tuned/{before,after}.txt; adopt the trial rows from 5 % gain.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; G="$T/🗑️generated/measure/tuned"; rm -rf "$G"; mkdir -p "$G"
export SOAK_MODELS="$PWD/.cache/native-mcp/local-models/note/location.local-test.json" SOAK_CATALOG="$PWD/.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" SEMIO_LOAD_TRACE=1
unset SEMIO_GUEST_PROFILE
for side in before after; do
  if [ $side = before ]; then gateway="${1:-$PWD/.cache/native-mcp/gateway-built}"; else gateway="${2:-$PWD/.cache/native-mcp/gateway-tuned}"; fi
  [ -x "$gateway" ] || { echo "error: no gateway at $gateway"; exit 1; }
  for edits in 0 1 7; do
    python3 "$T/runtime-soak/cut-log.py" "$T/cancel-wedge/workspace-semio/events.semio" $((edits + 1)) "$G/$side-cut$edits"
    while [ -e "$PWD/.cache/native-mcp/heavy-link.lock" ]; do sleep 15; done
    answer="$(node "$T/load-series/open.mjs" "$G/$side-cut$edits" "$G/$side-open$edits" "$gateway" 2>&1 | grep '^history_get')"
    echo "load edits=$edits $answer $(python3 "$T/load-series/summary.py" "$G/$side-open$edits/server.log")" | tee -a "$G/$side.txt"
  done
  SCRIPT=measure-verbs.mjs sh "$T/jobs-live.sh" "$G/$side-verbs" "$SOAK_MODELS" "$SOAK_CATALOG" "$gateway" 2 > "$G/$side-verbs.txt" 2>&1
  grep -E "^2-(action_prepare|action_invoke|undo) " "$G/$side-verbs.txt" | tee -a "$G/$side.txt"
  echo "load average: $(uptime | sed 's/.*averages: //')" | tee -a "$G/$side.txt"
done
