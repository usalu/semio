#!/bin/bash
# Arms the slice-worker heap summary (control file) when a service log shows the closure-graph stage start, disarms it once a summary is written.
T="$(cd "$(dirname "$0")" && pwd)"
LOGS=/var/folders/xq/z6t8hmcd0qj871bx0sj7pbn80000gn/T/semio-repo/501
CONTROL=$LOGS/slice-heap.json
OUT="$T/🗑️generated/heap"
mkdir -p "$OUT"
newest(){ ls -t "$LOGS"/host-*.log | head -1; }
log=$(newest); offset=$(wc -c < "$log")
echo "$(date +%T) watching $log from $offset" >> "$OUT/watch.log"
end=$(( $(date +%s) + 21600 ))
while [ "$(date +%s)" -lt "$end" ]; do
  current=$(newest)
  if [ "$current" != "$log" ]; then log=$current; offset=0; echo "$(date +%T) log switched to $log" >> "$OUT/watch.log"; fi
  size=$(wc -c < "$log")
  if [ "$size" -gt "$offset" ]; then
    if tail -c +$((offset+1)) "$log" | head -c $((size-offset)) | grep -aq '"command":"build:closure-graph"'; then
      echo "{\"directory\":\"$OUT\",\"thresholdMegabytes\":3000}" > "$CONTROL"
      echo "$(date +%T) armed ($log)" >> "$OUT/watch.log"
      for i in $(seq 1 1800); do
        if ls "$OUT"/slice-heap-*.json >/dev/null 2>&1; then rm -f "$CONTROL"; echo "$(date +%T) summary written, disarmed" >> "$OUT/watch.log"; exit 0; fi
        sleep 1
      done
      rm -f "$CONTROL"; echo "$(date +%T) timed out, disarmed" >> "$OUT/watch.log"; offset=$size
    fi
    offset=$size
  fi
  sleep 5
done
