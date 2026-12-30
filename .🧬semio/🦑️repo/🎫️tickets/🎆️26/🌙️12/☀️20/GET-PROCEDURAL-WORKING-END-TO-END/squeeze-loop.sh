#!/bin/bash
# Squeezes the component lane of a crate every two minutes while a run lives. Usage: [RUN_PATTERN=<pgrep -f pattern>] squeeze-loop.sh [<crate>]
ticket="$(cd "$(dirname "$0")" && pwd)"
squeeze="$ticket/../../☀️26/ARCHITECT-SPACE-PROGRAMMING-RELEASE-READINESS/squeeze-compiler-lane.py"
while pgrep -f "${RUN_PATTERN:-second-build/release\.sh}" > /dev/null; do
  for lane in "$HOME"/.l/3f08/x/p-16c1dec9/m/u/l/p*; do
    grep -q "\"${1:-semio-hub-procedural-component}\"" "$lane/lane.json" 2>/dev/null && echo "$(date +%T) $(python3 -I "$squeeze" "$lane" 1500 200 2>&1 | tail -1)"
  done
  sleep 120
done
