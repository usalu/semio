#!/bin/sh
# Usage: sh orf-workers.sh <stage> <test file> <log name>...: one worker run per log name; an unavailable answer is tried again after five minutes.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; stage=$1; file=$2; shift 2
for name in "$@"; do
 for attempt in 1 2 3 4 5 6; do
  answer=$(sh "$T/on-worker.sh" "$name" "$stage" "$file"); code=$?
  printf '== %s attempt %s exit %s %s\n%s\n' "$name" "$attempt" "$code" "$(date +%H:%M:%S)" "$answer"
  case "$answer" in *unavailable*) sleep 300;; *) break;; esac
 done
done
