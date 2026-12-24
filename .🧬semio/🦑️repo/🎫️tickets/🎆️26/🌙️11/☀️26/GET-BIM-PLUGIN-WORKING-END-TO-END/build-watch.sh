#!/bin/sh
# Ends at the first event of a running component build and names it: LINK (the component's cdylib starts), ERROR (compiler error, with the
# first lines), ENDED, or UNITS (that many units compiled since $3). usage: build-watch.sh <components-log> <cycle-out> <since-seconds> [units]
log=$1 out=$2 since=$3 units=${4:-0}
while :; do
  ps -Ao command | grep -q '[r]ustc .*--crate-name semio_hub_bim_component .*cdylib\|^[^ ]*/bun .*--crate-name semio_hub_bim_component .*cdylib' && { echo LINK; break; }
  grep -aqE '"level":"error"|^error(\[E[0-9]{4}\])?:|could not compile' "$log" 2>/dev/null && { echo ERROR; break; }
  grep -aq 'FAILED\|component ready' "$out" && { echo ENDED; break; }
  if [ "$units" -gt 0 ]; then
    n=$(python3 -I -c 'import json,sys
n=0
for l in open(sys.argv[1],errors="replace"):
    try: d=json.loads(l)
    except ValueError: continue
    n+=d["atMs"]>=int(sys.argv[2])*1000 and d["outcome"]!="local-hit"
print(n)' "$HOME/.l/3f08/x/p-16c1dec9/m/u/y/lookups.jsonl" "$since")
    [ "$n" -ge "$units" ] && { echo "UNITS $n"; break; }
  fi
  sleep 4
done
date +%T
