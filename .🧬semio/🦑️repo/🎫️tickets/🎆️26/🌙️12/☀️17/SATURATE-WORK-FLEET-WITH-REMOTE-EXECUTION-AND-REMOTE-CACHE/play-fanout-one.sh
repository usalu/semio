#!/bin/bash
# usage: play-fanout-one.sh <worker|any> <task-id>; retries readiness/scheduler timeouts; log under 🗑️generated/fanout/<task>-<worker>.log
W=$1; TASK=$2; H="$(cd "$(dirname "$0")" && pwd)"; L="$H/🗑️generated/fanout/${TASK##*:}-$W.log"; mkdir -p "$H/🗑️generated/fanout"; cd /Users/ueli/Documents/semio || exit 2
S=$(date +%s); echo "start $(date -u +%FT%TZ) $W $TASK" >> "$L"
for i in $(seq 1 40); do
  SEMIO_FLEET_RUN_FALLBACK=off env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo fleet run --on="$W" run --exclude-dependencies "$TASK" --language=en >> "$L" 2>&1
  rc=$?; [ $rc -eq 0 ] && break
  tail -4 "$L" | grep -qE "no ready checkout|scheduler status timed out|declined|insufficient storage|timed out|upload|no cut|no worker could take|No compatible" || break
  echo "[retry $i rc=$rc $(date -u +%FT%TZ) $(tail -2 "$L" | grep -v "^Run " | head -1 | cut -c1-120)]" >> "$L"; sleep 45
done
echo "exit $rc seconds $(($(date +%s)-S)) end $(date -u +%FT%TZ)" >> "$L"
