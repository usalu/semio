#!/bin/sh
# Counts git fsmonitor daemons (all, and per repo socket) once a minute for N minutes; usage: fsmonitor-count-watch.sh <minutes> <outfile>
n=${1:-30}; out=${2:-fsmonitor-count.log}
i=0
while [ "$i" -lt "$n" ]; do
  total=$(ps -axo command | grep -c '[g]it fsmonitor--daemon run')
  per=$(for p in $(ps -axo pid,command | awk '/[g]it fsmonitor--daemon run/{print $1}'); do lsof -a -p "$p" -U -Fn 2>/dev/null | grep '^n/.*fsmonitor--daemon.ipc' | head -1; done | sort | uniq -c | tr '\n' ';')
  echo "$(date +%H:%M:%S) total=$total per=[$per]" >> "$out"
  i=$((i+1)); sleep 60
done
