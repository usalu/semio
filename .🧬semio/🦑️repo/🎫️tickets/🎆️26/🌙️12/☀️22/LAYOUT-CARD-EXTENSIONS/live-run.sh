#!/bin/sh
# Builds the clone from the live tree and runs every Layout test. Live is edited while this runs, so a build that fails in a file
# which live has changed since (or changes within WAIT seconds) is synchronised and tried again, at most TRIES times.
# KEEP names the last good source state beside the clone; newer saved states are deleted.
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$HERE/../../../../../../.." && pwd)
FROZEN=${FROZEN:-/private/tmp/claude-501/s/133567992844/scratchpad/frozen}
KEEP=${KEEP:-$FROZEN-prev-175452}; TRIES=${TRIES:-8}; WAIT=${WAIT:-2700}; LOG="$HERE/🗑️generated/refresh.log"
n=0
while [ $n -lt "$TRIES" ]; do
  n=$((n + 1))
  for old in "$FROZEN"-prev-*; do [ "$old" = "$KEEP" ] || [ ! -d "$old" ] || rm -r "${old:?}"; done
  "$HERE/refresh-clone.sh" > /dev/null 2>&1
  [ -e "$FROZEN.refresh" ] || { echo "try $n: built $(date +%T)"; "$HERE/layout-full.sh"; grep -a '^test result' "$HERE/🗑️generated/full.log" | awk '{p+=$4;f+=$6} END{print "TOTAL passed",p+0,"failed",f+0}'; exit 0; }
  FILES=$(python3 "$HERE/live-run-files.py" "$LOG" "$FROZEN")
  echo "try $n failed $(date +%T): $(grep -aoE 'could not compile `[^`]+`' "$LOG" | sort -u | tr '\n' ' ')"
  [ -n "$FILES" ] || { grep -aE '^error' -A6 "$LOG" | cut -c1-240 | head -20; exit 1; }
  end=$(($(date +%s) + WAIT)); changed=
  while [ -z "$changed" ] && [ "$(date +%s)" -lt $end ]; do
    changed=$(printf '%s\n' "$FILES" | while IFS= read -r f; do cmp -s "$ROOT/$f" "$FROZEN/$f" || { echo "$f"; break; }; done)
    [ -n "$changed" ] || sleep 30
  done
  [ -n "$changed" ] || { echo "no change in live after $WAIT s"; printf '%s\n' "$FILES"; grep -aE '^error' -A6 "$LOG" | cut -c1-240 | head -24; exit 1; }
done
echo "gave up after $TRIES tries"; exit 1
