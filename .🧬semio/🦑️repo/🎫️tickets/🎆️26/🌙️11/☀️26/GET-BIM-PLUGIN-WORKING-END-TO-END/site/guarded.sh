#!/bin/sh
# 🛟️ Runs one browser script of the repository with a memory guard: it is stopped when the memory available by `repo capacity status` falls under 3 GB.
# usage from the repository root: sh guarded.sh <log file> <script> [argument]...; exit code of the script, 75 when the guard stopped it.
log=${1:?log}; shift; script=${1:?script}; mkdir -p "$(dirname "$log")"
available() { repo capacity status 2>/dev/null | sed -n 's/.*\[capacity\] \([0-9]*\) MB available.*/\1/p' | head -1; }
now=$(available); if [ -n "$now" ] && [ "$now" -lt 3072 ]; then echo "[guard] not started: $now MB available" | tee "$log"; exit 75; fi
: > "$log"; repo tools exec --light bun -- "$@" >> "$log" 2>&1 & run=$!
while kill -0 "$run" 2>/dev/null; do
  sleep 10; now=$(available)
  if [ -n "$now" ] && [ "$now" -lt 3072 ]; then echo "[guard] stopped: $now MB available" >> "$log"; pkill -f "bun.*$(basename "$script")"; wait "$run"; exit 75; fi
done
wait "$run"
