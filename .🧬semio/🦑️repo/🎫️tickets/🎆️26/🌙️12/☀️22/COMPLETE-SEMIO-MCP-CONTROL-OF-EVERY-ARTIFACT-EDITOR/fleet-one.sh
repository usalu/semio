#!/bin/bash
# ☝️ Offers checks of one copy of live-next one after the other: bash fleet-one.sh <digest> <plan>. Each line of the plan names a round, a workspace, native or wasm32-wasip2, crates separated by commas and, for test code, the word tests. The next line is offered only when the one before runs on a worker or has ended, so that no two requests take each other's room. WORKERS=.
T="$(cd "$(dirname "$0")" && pwd)"; D="$1"; G="$T/🗑️generated/fleet"
while read -r N W A C X <&3; do
  L="$G/crates-$N.log"; rm -f "$L"
  if [ "$X" = tests ]; then TESTS=1 bash "$T/fleet-crates.sh" "$N" "$W" "$A" "$C" "$D" </dev/null &
  else bash "$T/fleet-crates.sh" "$N" "$W" "$A" "$C" "$D" </dev/null & fi
  run=$!; until tail -n 6 "$L" 2>/dev/null | grep -aq 'running on' || ! kill -0 $run 2>/dev/null; do sleep 3; done; echo "$N runs or ended $(date +%T)"
done 3< "$2"
wait
