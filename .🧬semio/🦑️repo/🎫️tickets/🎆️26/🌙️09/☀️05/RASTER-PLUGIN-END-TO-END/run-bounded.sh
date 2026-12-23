#!/usr/bin/env bash
# Runs a test script of this ticket into a log and ends it when the capacity broker has not admitted it after 5 minutes.
here="$(dirname "$0")"; script="$1"; log="$2"; shift 2
set -m
bash "$here/$script" "$@" > "$log" 2>&1 &
run=$!
for _ in $(seq 1 30); do
  sleep 10
  kill -0 "$run" 2>/dev/null || break
  grep -q 'admitted command: 1 job(s), 1024 MB' "$log" && break
done
if kill -0 "$run" 2>/dev/null && ! grep -q 'admitted command: 1 job(s), 1024 MB' "$log"; then
  kill -TERM -- "-$run"
  echo "end rc=memory-wait" >> "$log"
fi
wait "$run"
