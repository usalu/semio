#!/usr/bin/env bash
# Usage: mutations-glue-rss-watch.sh <marker-file>; samples rustc RSS every 5 s until the marker file holds an exit line.
G="$(cd "$(dirname "$0")" && pwd)/🗑️generated"
while ! grep -q '^exit=' "$1" 2>/dev/null; do
  ps -axo rss=,args= | awk -v now="$(date +%H:%M:%S)" '/rustc --crate-name / && !/awk/ {match($0,/crate-name [A-Za-z0-9_]+/); printf "%s %d MB %s\n", now, $1/1024, substr($0,RSTART+11,RLENGTH-11)}' >> "$G/mg-rss.log"
  sleep 5
done
