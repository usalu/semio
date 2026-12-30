#!/bin/bash
# ⏸️ Guards the host disk during the release component build: at 16 GiB free or less it runs `repo cache gc` (which skips held and recent entries) and notes it in the coordination file; below the pause limit it stops the build, whose lane and finished units stay. Ends when release.sh ends. Usage: disk-pause.sh [<minimum free GiB>]
limit="${1:-15}"; ticket="$(cd "$(dirname "$0")" && pwd)"; cd "$ticket/../../../../../../.." || exit 1
tree() { local child; for child in $(pgrep -P "$1"); do tree "$child"; done; echo "$1"; }
free() { df -g "$HOME" | awk 'NR>1{print $4}'; }
while run="$(pgrep -f "${RUN_PATTERN:-second-build/release\.sh}" | head -1)"; [ -n "$run" ]; do
  now="$(free)"
  if [ "$now" -le 16 ]; then
    repo cache gc > "$ticket/🗑️generated/cache-gc.log" 2>&1
    echo "- $(date +%H:%M) build: disk at $now GiB, ran repo cache gc, now $(free) GiB free (log 🗑️generated/cache-gc.log)." >> "$ticket/coordination-1222.md"
    now="$(free)"
    if [ "$now" -lt "$limit" ]; then kill $(tree "$run") 2>/dev/null; echo "PAUSED $(date +%T): $now GiB free"; exit 1; fi
  fi
  sleep 60
done
echo "release ended $(date +%T)"
