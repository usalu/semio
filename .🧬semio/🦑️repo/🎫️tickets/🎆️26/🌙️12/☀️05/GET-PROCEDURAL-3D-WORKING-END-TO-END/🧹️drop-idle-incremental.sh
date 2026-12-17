#!/bin/sh
# 🧹️ Watches the rust image every 30 s; below MIN_FREE_GIB (default 6) it removes the incremental caches of every cargo lane no process holds open (cargo rebuilds them); usage: drop-idle-incremental.sh [min-free-gib] [hours].
L="$(cd "$(dirname "$0")/../../../../../../.." && pwd)/.cache/b/r/m/u/l"
MIN="${1:-6}"; END=$(( $(date +%s) + ${2:-12} * 3600 ))
while [ "$(date +%s)" -lt "$END" ]; do
  free=$(df -k "$L" | awk 'NR==2{print int($4/1048576)}')
  if [ "$free" -lt "$MIN" ]; then
    for lane in "$L"/*/; do
      [ "$(lsof +D "$lane" 2>/dev/null | wc -l | tr -d ' ')" = 0 ] || continue
      find "$lane" -maxdepth 3 -type d -name incremental -prune -exec rm -rf {} +
      echo "$(date +%T) dropped incremental in $(basename "$lane") (free was ${free} GiB)"
    done
    df -h "$L" | tail -1
  fi
  sleep 30
done
