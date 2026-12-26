#!/bin/sh
# 🔁️ Repeats the seven-edit cold load until it faults, at most $1 runs: sh until-fault.sh [runs]. Uses gateway-final-trace-2 as soon
# as it exists, else gateway-final-trace; waits while 🗑️generated/runtime/pause-runs exists (another agent measures).
cd "$(dirname "$0")/.." || exit 1
N=/Users/ueli/Documents/semio/.cache/native-mcp; O="$PWD/🗑️generated/measure/until-fault"; P="$PWD/🗑️generated/runtime/pause-runs"
export SEMIO_LOAD_TRACE=1 SEMIO_GUEST_PROFILE=1 SOAK_MODELS="$N/local-models-trace/note/location.local-test.json" SOAK_CATALOG="$N/sets/2/catalog"
i=1
while [ "$i" -le "${1:-8}" ]; do
  while [ -e "$P" ]; do sleep 15; done
  G="$N/gateway-final-trace-2"; grep -q "gateway final-trace-2: ok" 🗑️generated/editors/wave-status.txt || G="$N/gateway-final-trace"
  a="$(node load-series/open.mjs "$PWD/🗑️generated/measure/final-trace/cut7" "$O/run$i" "$G" 2>&1 | grep '^history_get')"
  echo "$(date +%T) run $i ${G##*/}: $(printf '%s' "$a" | cut -c1-2500) | $(python3 load-series/summary.py "$O/run$i/server.log")"
  case "$a" in *" ok"*) : ;; *) echo "FAULTED at run $i: $O/run$i"; exit 0 ;; esac
  i=$((i+1))
done
echo "no fault in $((i-1)) runs"
