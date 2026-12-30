#!/bin/sh
# 👀️ Reports finished compile jobs, a compile without a new crate for ten minutes, a dead runner, completeness of the component sources, publication and high swap. Usage: sh watch-jobs.sh
cd "$(dirname "$0")/🗑️generated" || exit 1
store=/Volumes/semio-store/v1/origins/g1-m02/segments
swap=0; lines=$(grep -c . runner.log); missing=""; segment=$(ls $store | tail -1); crates=""; since=$(date +%s)
while sleep 15; do
  now=$(date +%s)
  used=$(sysctl -n vm.swapusage | sed -E 's/.*used = ([0-9]+).*/\1/')
  if [ "$used" -gt 3500 ] && [ $((used-swap)) -gt 500 ]; then echo "SWAP HIGH: $used MB"; swap=$used; fi
  n=$(grep -c . runner.log)
  if [ "$n" -gt "$lines" ]; then tail -$((n-lines)) runner.log | grep -E "^DONE|round [2-9]|Error" | cut -c1-260; lines=$n; fi
  ps -axo command | grep -q "[P]ython.*one-local-cargo.py run" || { echo "RUNNER GONE"; sleep 300; }
  job=$(grep "^START" runner.log | tail -1 | cut -d' ' -f2)
  if [ ! -f "jobs/$job.result" ]; then
    count="$job $(grep -cE '^ +(Checking|Compiling) ' "jobs/$job.log" 2>/dev/null)"
    if [ "$count" != "$crates" ]; then crates=$count; since=$now; elif [ $((now-since)) -gt 600 ]; then echo "STALLED 10 min at $count crates: $(tail -1 "jobs/$job.log" | cut -c1-200)"; since=$now; fi
  fi
  if [ -s missing.txt ]; then
    count=$(python3 -I ../missing-for-us.py missing.txt | head -1 | grep -oE "components [0-9]+")
    if [ "$count" = "components 0" ] && [ "$missing" != "$count" ]; then echo "COMPONENT SOURCES COMPLETE"; fi
    missing=$count
  fi
  last=$(ls $store 2>/dev/null | tail -1)
  if [ -n "$last" ] && [ "$last" != "$segment" ]; then echo "PUBLISHING AGAIN: $last"; segment=$last; fi
done
