#!/bin/sh
# 🧪 Reruns layers-arrange step 33 under CPU stress (N yes processes) against a served draw URL.
cd "$(dirname "$0")/../../../../../../.."
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
URL="$1"; HOGS="${2:-20}"; RUNS="${3:-4}"; LOCALE="${4:-en}"; TAG="${5:-bs}"
export PLAYWRIGHT_BROWSERS_PATH="$PWD/.🧬semio/🦑️repo/⚡️cache/tools/ms-playwright" SEMIO_DEV_STALE_COMPONENT_POLICY=serve DRAW_ARRANGE_DELETE_TRACE=1 DRAW_ARRANGE_CONSOLE=1 DRAW_ARRANGE_RETRY_UNDO=1
PIDS=""
i=0; while [ $i -lt "$HOGS" ]; do yes > /dev/null & PIDS="$PIDS $!"; i=$((i+1)); done
trap 'kill $PIDS 2>/dev/null' EXIT INT TERM
n=1; while [ $n -le "$RUNS" ]; do
  repo capacity run --memory=1500 --cpu=1 -- repo tools exec --light bun -- "$T/journey-layers-arrange-28.mjs" --serve "$URL" --locale "$LOCALE" --only 33 --output "$G/$TAG-$LOCALE-$n" > "$G/$TAG-$LOCALE-$n.log" 2>&1
  echo "run $n exit $? $(grep -h 'PASS 33\|FAIL 33' "$G/$TAG-$LOCALE-$n.log")"
  n=$((n+1))
done
