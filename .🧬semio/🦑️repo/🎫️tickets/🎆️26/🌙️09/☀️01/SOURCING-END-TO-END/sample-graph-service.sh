#!/bin/sh
# 🔬️ Samples the overlay graph service tree of a dev launch when it sits in source.served past a threshold: process table with states and CPU, plus a 3 s `sample` of each tree member (macOS), so a real hang shows where it blocks.
# Usage: sample-graph-service.sh <launch-dir> <out-dir>
set -u
launch=$1 out=$2 log=/Users/ueli/Documents/semio/.cache/f/host-log
mkdir -p "$out"
while [ ! -f "$launch/owner.exit" ]; do
  host=$(ls -t "$log"/host-*.log 2>/dev/null | head -1)
  if [ -n "$host" ] && tail -c 4000 "$host" | grep -qE "still working after (1[5-9][0-9]|[2-9][0-9][0-9]) s"; then
    root=$(pgrep -f "o-[0-9a-f]*/w/.*repo service host run" | head -1)
    if [ -n "$root" ]; then
      stamp=$(date +%H%M%S)
      ps -A -o pid=,ppid=,stat=,time=,rss=,command= > "$out/ps-$stamp.txt"
      for pid in $root $(pgrep -P "$root") $(for c in $(pgrep -P "$root"); do pgrep -P "$c"; done); do sample "$pid" 3 -file "$out/sample-$stamp-$pid.txt" >/dev/null 2>&1; done
      tail -c 6000 "$host" > "$out/host-$stamp.log"
      sleep 60
    fi
  fi
  sleep 10
done
