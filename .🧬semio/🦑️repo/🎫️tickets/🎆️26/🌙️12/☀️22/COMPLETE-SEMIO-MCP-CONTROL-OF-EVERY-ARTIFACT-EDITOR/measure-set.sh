#!/bin/sh
# 📏️ The wave-decision table for one frozen set or for the just built files, in one go (profiler on): sh measure-set.sh <set folder|built> <out name>. Writes 🗑️generated/measure/<out name>/table.txt.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"
G="$T/🗑️generated/measure/$2"; rm -rf "$G"; mkdir -p "$G"
if [ "$1" = built ]; then
  # the freshly built files before take-set: gateway-built, the local note model and the copy's generated catalog
  GATEWAY="$PWD/.cache/native-mcp/gateway-built"; MODELS="$PWD/.cache/native-mcp/local-models/note/location.local-test.json"; CATALOG="$PWD/.cache/native-mcp/src/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated"
else
  B="$(cd "$1" && pwd)"; GATEWAY="$B/gateway"; MODELS="$B/note/location.local-test.json"; CATALOG="$B/catalog"
fi
# MEASURE_MODELS names another model manifest (another link of the same source); no gateway starts while a heavy link runs
MODELS="${MEASURE_MODELS:-$MODELS}"
quiet() { while [ -e "$PWD/.cache/native-mcp/heavy-link.lock" ]; do sleep 15; done; }
export SOAK_MODELS="$MODELS" SOAK_CATALOG="$CATALOG" SEMIO_LOAD_TRACE=1 SEMIO_GUEST_PROFILE=1
for edits in 0 1 7; do
  python3 "$T/runtime-soak/cut-log.py" "$T/cancel-wedge/workspace-semio/events.semio" $((edits + 1)) "$G/cut$edits"
  quiet
  answer="$(node "$T/load-series/open.mjs" "$G/cut$edits" "$G/open$edits" "$GATEWAY" 2>&1 | grep '^history_get')"
  echo "load edits=$edits $answer $(python3 "$T/load-series/summary.py" "$G/open$edits/server.log")" | tee -a "$G/table.txt"
done
quiet
SCRIPT=measure-verbs.mjs sh "$T/jobs-live.sh" "$G/verbs" "$SOAK_MODELS" "$SOAK_CATALOG" "$GATEWAY" 2 > "$G/verbs.txt" 2>&1
grep -E "^2-(undo|filter|checkpoint|action_prepare|action_invoke) |call Mfuel" "$G/verbs.txt" | tee -a "$G/table.txt"
{ echo "input calls, three largest per trace:"; for f in "$G"/open*/server.log "$G"/verbs/trace-*.txt; do [ -f "$f" ] && echo "$(basename "$(dirname "$f")")/$(basename "$f"): $(grep -o 'input-calls=[0-9]*' "$f" | cut -d= -f2 | sort -rn | head -3 | tr '\n' ' ')"; done; uptime; } | tee -a "$G/table.txt"
