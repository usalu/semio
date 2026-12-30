#!/bin/sh
# Starts the waiting norm runs one after another: at most NORM_BUILDS builds at a time, so that no run holds memory without a build folder.
# <list file>.limit and <list file>.memory set the number of builds and the booking in MB; both may change while the queue runs.
# Usage: norm-queue.sh <list file>; each line: <norm> <mode> [cargo arguments]. The file may be edited while the queue runs.
cd "$(dirname "$0")" && T=$PWD && cd /Users/ueli/Documents/semio || exit 1
BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
list=$1; done_list=$list.started; : >> "$done_list"
while :; do
  running=$(ps axo command= | LC_ALL=C grep -cE '^[^ ]*bin/cargo (test|build) ' || true)
  queued=$(ps axo command= | LC_ALL=C grep -cE '^[^ ]*repo capacity run --memory=[0-9]* --cpu=[0-9]* -- repo cargo .*norm-frozen' || true)
  [ "$queued" -gt "$running" ] && running=$queued
  # A run counts from its start: while it still syncs or waits for memory it has neither a cargo nor a capacity process of its own.
  started=$(ps axo pid=,ppid=,command= | LC_ALL=C awk '$3=="sh" && $4 ~ /norm-frozen-build\.sh$/ { p[$1]=$2 } END { for (i in p) if (!(p[i] in p)) n++; print n+0 }')
  [ "$started" -gt "$running" ] && running=$started
  limit=$(cat "$list.limit" 2>/dev/null || echo 2)
  if [ "$running" -lt "$limit" ]; then
    line=$(grep -vxFf "$done_list" "$list" | grep -v '^#' | head -1)
    if [ -n "$line" ]; then
      # A build folder holds 16 GiB; one that is over half full is retired while idle, its units come back from the store. A new folder is only born with about 53 GB free (Rust floor 17.5 % of the volume plus 9 GiB), so it is kept when that room would be missing.
      for d in .cache/b/r/s/*/; do
        [ "$running" -eq 0 ] && [ -d "$d" ] && [ $(( $(df -m /System/Volumes/Data | tail -1 | awk '{print $4}') + $(du -sm "$d" | cut -f1) )) -gt 60000 ] && [ "$(du -sm "$d" | cut -f1)" -gt "${NORM_LANE_MB:-8000}" ] || continue
        l=$(basename "$d"); for try in 1 2 3 4 5 6 7 8; do case "$("$BUN" "$T/tooling-slot-scripts/retire-idle-lane.ts" "$l" 2>&1 | tail -1)" in *'"live":false'*) echo "$(date +%T) $("$BUN" "$T/tooling-slot-scripts/retire-idle-lane.ts" "$l" --go 2>&1 | tail -1)"; break;; esac; sleep 10; done
      done
      echo "$line" >> "$done_list"; set -- $line; n=$1; m=$2; shift 2
      k=2; while [ -e "$T/🗑️generated/$n-$m-$k.txt" ]; do k=$((k+1)); done
      echo "$(date +%T) start $n $m -> $n-$m-$k.txt"
      ( NORM_OFFLOAD=distribute NORM_PARALLELISM=12 NORM_MEMORY="$(cat "$list.memory" 2>/dev/null || echo 1700)" sh "$T/norm-frozen-build.sh" "$n" "$m" "$@" > "$T/🗑️generated/$n-$m-$k.txt" 2>&1; code=$?; echo "$(date +%T) end $n $m exit $code" ) &
      sleep 90
    fi
  fi
  sleep 15
done
