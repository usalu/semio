#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
v="$ticket/🗑️generated/release-verdicts.txt"
while ! grep -q "release-live-build exit=0" "$v" 2>/dev/null; do
  [ $(grep -c "release-live-build exit=" "$v") -ge 2 ] && grep -q "release-live-build exit=[1-9]" "$v" && ! pgrep -f build-release-cohort-live >/dev/null && exit 1
  pgrep -f build-release-cohort-live >/dev/null || { grep -q "release-live-build exit=0" "$v" || exit 1; }
  sleep 15
done
"$ticket/run-release-suite.sh"
"$ticket/stop-release-server.sh" >> "$v" 2>&1
"$ticket/run-release-independence.sh"
echo "chain-release done at $(date +%T)" >> "$v"
