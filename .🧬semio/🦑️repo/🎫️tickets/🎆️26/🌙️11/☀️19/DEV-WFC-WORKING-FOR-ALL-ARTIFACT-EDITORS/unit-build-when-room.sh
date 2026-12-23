#!/usr/bin/env bash
# 🚪️ Queues the install build first as soon as the tree is complete; queues it again while the host refuses the grant.
T="$(cd "$(dirname "$0")" && pwd)"; L="$T/🗑️generated/unit-memory-build.log";
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never
for turn in 1 2 3; do
  python3 "$T/unit-resolve.py" | grep -q ' 0 gaps' || { echo "tree incomplete $(date +%H:%M)"; python3 "$T/unit-resolve.py"; exit 3; }
  date "+start $turn %H:%M"
  repo capacity run --memory=2457 --jobs=2 -- repo "$T/unit-memory-activate/📜️script.ts" build > "$L" 2>&1 &
  build=$!
  for i in $(seq 40); do
    k="$(repo capacity status 2>&1 | sed -n 's/^\[capacity\]   waiting \([0-9a-f]*\) command: wants [0-9] job(s), 2457 MB.*/\1/p' | head -1)"
    [ -n "$k" ] && { repo scheduler prioritize "$k" 2>&1 | grep priority; break; }
    kill -0 $build 2>/dev/null || break
    sleep 4
  done
  wait $build; code=$?
  grep -q 'needs at least 2457 MB' "$L" || { echo "ended $code $(date +%H:%M)"; exit $code; }
  echo "host refused the grant $(date +%H:%M)"; sleep 60
done
