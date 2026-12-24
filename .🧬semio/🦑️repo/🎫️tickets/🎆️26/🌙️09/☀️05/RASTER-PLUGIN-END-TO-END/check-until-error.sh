#!/usr/bin/env bash
# Usage: RASTER_SOURCES=<folder> check-until-error.sh <log-name>
# Checks the raster workspace of <folder>. Starts again while the host has no memory to admit the run, keeps its queued
# request at the front, and ends at the first compiler error (printed) or when the check is through.
cd "$(dirname "$0")/../../../../../../.." || exit 2
ticket=$(cd "$(dirname "$0")" && pwd)
name=$1
descendants() { local child; for child in $(pgrep -P "$1"); do echo "$child"; descendants "$child"; done; }
end_group() {
  local groups group own
  own=$(ps -o pgid= -p $$ | tr -d ' ')
  groups=$(ps -o pgid=,command= -p "$(echo $mine | tr ' ' ',')" | awk -v own="$own" '$1!=own && ($2=="repo" && $3=="cargo" || $2 ~ /\/bin\/cargo$/){print $1}' | sort -u)
  for group in $groups; do kill -TERM -- "-$group" 2>/dev/null; done
}
for attempt in $(seq 1 60); do
  echo "attempt $attempt $(date +%H:%M:%S)"
  bash "$ticket/check-raster-crates.sh" check "$name" all &
  run=$!; log=""; prioritized=" "
  while kill -0 "$run" 2>/dev/null; do
    sleep 10
    mine=$(descendants "$run" | tr '\n' ' ')
    while read -r id pid; do
      [[ " $mine " == *" $pid "* && "$prioritized" != *" $id "* ]] && repo scheduler prioritize "$id" >/dev/null 2>&1 && prioritized="$prioritized$id "
    done < <(repo capacity status 2>/dev/null | sed -nE 's/^\[capacity\] +waiting ([^ ]+) .*pid ([0-9]+).*/\1 \2/p')
    if [ -z "$log" ] || [ ! -e "$log" ]; then
      for pid in $mine; do
        file=$(lsof -a -p "$pid" -d 1 -Fn 2>/dev/null | grep '^n/' | cut -c2-)
        case "$file" in */T/tmp.*) log=$file; break ;; esac
      done
    fi
    if [ -n "$log" ] && grep -qaE '^error(\[E[0-9]+\])?: ' "$log" 2>/dev/null; then
      sleep 20
      echo "first error $(date +%H:%M:%S)"
      grep -aE -A8 '^error(\[E[0-9]+\])?: ' "$log" 2>/dev/null | head -80 | cut -c1-240
      end_group
      wait "$run"
      exit 1
    fi
  done
  wait "$run"; rc=$?
  kept="$ticket/🗑️generated/$name.txt"
  if [ "$rc" = 0 ]; then echo "clean $(date +%H:%M:%S)"; exit 0; fi
  if ! grep -qa 'Capacity execution failed' "$kept"; then
    echo "ended rc=$rc $(date +%H:%M:%S)"
    grep -aE -A8 '^error(\[E[0-9]+\])?: ' "$kept" | head -80 | cut -c1-240
    exit "$rc"
  fi
  grep -a 'Capacity execution failed' "$kept" | cut -c1-400
  sleep 60
done
echo "never admitted"
exit 2
