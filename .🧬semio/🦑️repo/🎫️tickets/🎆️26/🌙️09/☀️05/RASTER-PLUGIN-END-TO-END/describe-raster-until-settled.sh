#!/usr/bin/env bash
cd "${1:-$(dirname "$0")/../../../../../../..}" || exit 2
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off
before=none
for attempt in $(seq 1 20); do
  log=$(mktemp)
  repo ./📜️script.ts components describe raster --profile prototype 2>&1 | tee "$log"
  rc=${PIPESTATUS[0]}
  errors=$(grep -aE '^error(\[E|: )' "$log" | grep -av 'could not compile' | sort -u)
  rm -f "$log"
  echo "attempt $attempt rc=$rc errors=$(printf '%s' "$errors" | grep -c '')"
  [ "$rc" -eq 0 ] && break
  [ -n "$errors" ] && [ "$errors" = "$before" ] && break
  before=${errors:-none}
  sleep 20
done
echo "end rc=$rc"
