#!/bin/bash
cd "$(dirname "$0")/../../../../../../.." || exit 2
out="$(dirname "$0")/🗑️generated/stage-edit/watch.log"
start="$(date -u +%Y-%m-%dT%H:%M:%S)"
echo "watch from $start" > "$out"
for n in $(seq 1 14); do
  now="$(date -u +%H:%M:%S)"
  rows="$(env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo fleet why-not-ready --language=en 2>/dev/null | grep '^g1-')"
  ready="$(echo "$rows" | grep -c 'reports setup ready')"
  working="$(echo "$rows" | grep -c 'working in stage')"
  failed="$(echo "$rows" | grep -c 'loop-failed')"
  handovers="$(grep -c 'scheduler code changed, restarting' .cache/f/sidecars/build-scheduler.log)"
  echo "$now ready=$ready working=$working loop-failed=$failed scheduler-restarts-total=$handovers" >> "$out"
  echo "$rows" | grep 'reports setup ready' | cut -d: -f1 | tr '\n' ' ' >> "$out"; echo >> "$out"
  sleep 120
done
echo done >> "$out"
