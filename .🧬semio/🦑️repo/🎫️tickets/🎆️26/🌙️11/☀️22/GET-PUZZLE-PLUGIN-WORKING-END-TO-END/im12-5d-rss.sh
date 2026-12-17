#!/usr/bin/env bash
# 📈 Samples every 2 s the pid, command, crate name and RSS (MB) of all descendants of one wrapper pid (the run's own processes only) until the wrapper ends. Usage: im12-5d-rss.sh <wrapper pid> <log>
root=$1; log=$2
descendants() { echo "$1"; for c in $(ps -o pid= --ppid "$1"); do descendants "$c"; done; }
while kill -0 "$root" 2>/dev/null; do
  now=$(date +%T); total=0
  for p in $(descendants "$root"); do
    line=$(ps -o rss=,comm=,args= -p "$p" 2>/dev/null) || continue
    rss=$(echo "$line" | awk '{print int($1/1024)}'); comm=$(echo "$line" | awk '{print $2}')
    crate=$(echo "$line" | grep -o -- '--crate-name [^ ]*' | head -1 | cut -d' ' -f2)
    total=$((total + rss))
    [ "$rss" -ge 200 ] && echo "$now pid=$p comm=$comm crate=${crate:--} rss=${rss}MB" >> "$log"
  done
  echo "$now total=${total}MB" >> "$log"
  sleep 2
done
