#!/bin/zsh
T="$1"; log="$T/🗑️generated/cache503/monitor.log"; out="$T/🗑️generated/cache503/restart.log"
cd /Users/ueli/Documents/semio
batches=("m01 m03 m06" "m07 m08 m10" "m11 m12 m13" "m14 m15 m16" "m17 m18 m20" "m21")
for b in "${batches[@]}"; do
  echo "$(date -u +%T) batch $b" >> "$out"
  for o in ${=b}; do (env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT timeout 200 repo fleet mesh call g1-$o restart-replica --language=en > "$T/🗑️generated/cache503/restart-$o.txt" 2>&1; echo "$(date -u +%T) $o exit $?" >> "$out") & done
  wait
  for i in $(seq 1 16); do sleep 15; n=$(tail -1 "$log" | sed -E 's/.*roster=([0-9]+).*/\1/'); [ "$n" -ge 15 ] 2>/dev/null && break; done
  echo "$(date -u +%T) roster after batch: $(tail -1 $log | sed -E 's/.*roster=([0-9a-z]+).*/\1/')" >> "$out"
done
echo "$(date -u +%T) done" >> "$out"
