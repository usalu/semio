#!/bin/sh
# 👀️ Usage: watch-tests.sh [minutes]; ends when a GIS build log written after the start shows a new compile error, a failed test or the end of a package run, and prints a summary of each log.
cd "$(dirname "$0")/.." || exit 1
pattern='^error(\[|:)|^test .* FAILED|^\[gis-tests\] (all packages passed|failed:)|^stage cargo failed'
logs() { ls gismap/*/gismap-test.log gismap/*/renderer-check.log gisterrain/*/test-ws.txt gisterrain/*/test-surface.txt gisterrain/*/check.txt 2>/dev/null; }
state() { logs | while read -r log; do printf '%s %s\n' "$log" "$(grep -acE "$pattern" "$log")"; done; }
before="$(state)"; end=$(( $(date +%s) + ${1:-240} * 60 ))
while [ "$(date +%s)" -lt "$end" ]; do
  now="$(state)"
  if [ "$now" != "$before" ] && printf '%s\n' "$now" | awk '$NF > 0' | grep -q .; then sleep 20; break; fi
  before="$now"; sleep 20
done
logs | while read -r log; do
  echo "## $log $(stat -f %Sm -t %H:%M "$log"): $(grep -acE '^ *(Compiling|Checking)' "$log") crates, $(grep -acE '^error' "$log") errors, $(grep -aE '^test result' "$log" | awk '{p += $4; f += $6} END {print p + 0 " passed, " f + 0 " failed"}')"
  grep -aE "$pattern|^\[gis-tests\]" "$log" | tail -12 | cut -c1-220
done
