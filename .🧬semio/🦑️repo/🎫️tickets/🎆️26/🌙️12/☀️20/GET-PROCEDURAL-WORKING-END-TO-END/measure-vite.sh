#!/bin/bash
# 📏️ Runs the trial build and samples the memory of its Vite processes every second; ends the build above the limit. Usage: measure-vite.sh [limit MB] (samples: 🗑️generated/vite-memory.log)
ticket="$(cd "$(dirname "$0")" && pwd)"; limit="${1:-6500}"; samples="$ticket/🗑️generated/vite-memory.log"; : > "$samples"
"$ticket/site-trial.sh" > /dev/null 2>&1 & build=$!
peak=0
while kill -0 "$build" 2>/dev/null; do
  now=$(ps -axo rss=,command= | awk '/node_modules\/vite\/bin\/vite\.js build/ && !/awk/ {s+=$1} END {print int(s/1024)}')
  phase=$(grep -v '^\[' "$ticket/🗑️generated/site-trial.log" 2>/dev/null | grep -o 'Bundling\|transforming\|modules transformed\|rendering chunks\|computing gzip' | tail -1)
  echo "$(date +%T) $now ${phase}" >> "$samples"
  [ "$now" -gt "$peak" ] && peak=$now
  if [ "$now" -gt "$limit" ]; then pkill -f 'node_modules/vite/bin/vite.js build'; echo "over the limit, ended" >> "$samples"; fi
  sleep 1
done
wait "$build"; echo "exit $? peak ${peak} MB"; echo "peak ${peak}" >> "$samples"
