#!/bin/sh
# Trial run of the copy: serve-app.sh with its output in 🗑️generated/app-copy.log; stops it below FLOOR GiB of free disk.
HERE=$(cd "$(dirname "$0")" && pwd)
FLOOR=${FLOOR:-10}
LOG="$HERE/🗑️generated/app-copy.log"
mkdir -p "$HERE/🗑️generated"
set -m
"$HERE/serve-app.sh" > "$LOG" 2>&1 &
PID=$!
echo "$PID" > "$HERE/🗑️generated/app-copy.pid"
trap 'kill -TERM -- -$PID 2>/dev/null' INT TERM
while kill -0 $PID 2>/dev/null; do
  free=$(df -g /private/tmp | awk 'NR==2 {print $4}')
  [ "$free" -ge "$FLOOR" ] || { echo "trial: stopped, disk $free GiB" >> "$LOG"; kill -TERM -- -$PID; break; }
  sleep 5
done
wait $PID
echo "trial: exit $?" >> "$LOG"
