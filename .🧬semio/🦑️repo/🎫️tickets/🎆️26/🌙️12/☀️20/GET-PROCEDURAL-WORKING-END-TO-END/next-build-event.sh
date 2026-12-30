#!/bin/bash
# 🔔️ Waits for the next stage line or the first fault of the component build, prints it and ends. Usage: next-build-event.sh <log>
log="$1"; folder="$(dirname "$log")"; name="$(basename "$log")"; sleep 45; count=$(($(wc -l < "$log")))
while true; do
  now=$(($(wc -l < "$log" 2>/dev/null || echo 0))); newest="$(find "$folder" -maxdepth 1 -name "$name.[dcr]*" -print0 | xargs -0 ls -t 2>/dev/null | head -1)"
  [ "$now" -gt "$count" ] && { tail -n +$((count + 1)) "$log"; break; }
  fault="$(grep -E '(^|: )error(\[E[0-9]+\])?: |warden cancelled|storage refused|LockRefused' "$newest" 2>/dev/null | head -3 | cut -c1-230)"
  [ -n "$fault" ] && { echo "FAULT $fault"; break; }
  sleep 15
done
grep 'native-build\]' "$newest" 2>/dev/null | tail -1 | cut -c1-120
