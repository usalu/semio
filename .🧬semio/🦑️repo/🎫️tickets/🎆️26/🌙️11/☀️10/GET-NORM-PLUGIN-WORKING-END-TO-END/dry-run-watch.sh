#!/bin/sh
# Repeats the dry run of the pause plan every 20 minutes (live is only read) and ends when a step no longer applies that is not among the ids given as arguments. Its own rehearsal folder is removed after each run.
cd "$(dirname "$0")" && T=$PWD && cd /Users/ueli/Documents/semio || exit 1
BUN=$(echo "$HOME"/Library/Caches/semio/runtimes/bun/90987a*/bun)
while :; do
  OUT=$("$BUN" "$T/build-pause.ts" 2>&1)
  RUN=$(printf '%s\n' "$OUT" | sed -n 's/^rehearsal; run folder \(.*\); [0-9]* build processes running$/\1/p' | head -1)
  NEW=$(printf '%s\n' "$OUT" | grep -E '^(REFUSED|blocked) ')
  for id in "$@"; do NEW=$(printf '%s\n' "$NEW" | grep -Ev "^(REFUSED|blocked) +$id "); done
  case "$RUN" in */T/build-pause-??????) rm -rf "$RUN" ;; esac
  if [ -n "$NEW" ]; then echo "$(date +%T) no longer applies:"; printf '%s\n' "$OUT" | grep -E -A3 '^(REFUSED|blocked) ' | cut -c1-600; exit 0; fi
  printf '%s\n' "$OUT" | grep -Eq '^(all [0-9]+ steps rehearsed|NOT COMPLETE: [0-9]+ of)' || { echo "$(date +%T) the dry run itself failed:"; printf '%s\n' "$OUT" | tail -15 | cut -c1-600; exit 1; }
  echo "$(date +%T) all steps apply"
  sleep 1200
done
