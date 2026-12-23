#!/usr/bin/env bash
# Usage: RASTER_SOURCES=<folder> test-group.sh <log-name> <crate>...
# Runs check-raster-crates.sh test for one small group, moves its queued capacity request to the front, and ends its own
# cargo processes when a compiler step has waited more than GROWTH_LIMIT seconds (default 300) for memory growth, or
# when a queued request exceeds what this host can provide. RASTER_MEMORY sets the reservation of the check script.
cd "$(dirname "$0")/../../../../../../.." || exit 2
ticket=$(cd "$(dirname "$0")" && pwd)
name=$1; shift
limit=${GROWTH_LIMIT:-300}
bash "$ticket/check-raster-crates.sh" test "$name" "$@" &
run=$!
descendants() { local child; for child in $(pgrep -P "$1"); do echo "$child"; descendants "$child"; done; }
prioritized=""
own=$(ps -o pgid= -p $$ | tr -d ' ')
end_group() {
  local groups group
  groups=$(ps -o pgid=,command= -p "$(echo $mine | tr ' ' ',')" | awk -v own="$own" '$1!=own && ($2=="repo" && $3=="cargo" || $2 ~ /\/bin\/cargo$/){print $1}' | sort -u)
  for group in $groups; do kill -TERM -- "-$group" 2>/dev/null; done
  sleep 20
  for group in $groups; do kill -KILL -- "-$group" 2>/dev/null; done
}
while kill -0 "$run" 2>/dev/null; do
  sleep 30
  mine=" $(descendants "$run" | tr '\n' ' ') "
  status=$(repo capacity status 2>/dev/null)
  while read -r id label since pid; do
    [ -n "$pid" ] && [[ "$mine" == *" $pid "* ]] || continue
    reason=$(echo "$status" | grep -a -F "[capacity]   $id " | grep -a -E 'exceeds|host can provide')
    if [ -n "$reason" ]; then
      echo "$reason"
      end_group
      pkill -TERM -P "$run" 2>/dev/null
      continue
    fi
    if [[ "$label" == command: && "$prioritized" != *"$id"* ]]; then
      repo scheduler prioritize "$id" >/dev/null 2>&1 && prioritized="$prioritized $id" && echo "prioritized $id"
    elif [[ "$label" == *growth* && "$since" -gt "$limit" ]]; then
      echo "growth wait ${since}s ($label pid $pid); ending this group"
      ps -o pid=,command= -p "$(echo $mine | tr ' ' ',')" | grep -a -E 'rustc .*--crate-name' | grep -aoE -- '--crate-name [a-z0-9_]+' | sort -u
      end_group
    fi
  done < <(echo "$status" | sed -nE 's/^\[capacity\] +waiting ([^ ]+) ([^ ]+) .*since ([0-9]+)s, pid ([0-9]+).*/\1 \2 \3 \4/p')
done
wait "$run"
