#!/bin/bash
# usage: play-job.sh <name> <target> <manifest> [cargo args...]; reruns on capacity tempfails only; log play-jobs/<name>.log
N=$1; T=$2; M=$3; shift 3
D="$(cd "$(dirname "$0")" && pwd)/🗑️generated/play-jobs"
mkdir -p "$D"; cd /Users/ueli/Documents/semio || exit 2
S=$(date +%s); i=0; L=0; T=0
echo "start $(date -u +%FT%TZ) $N" >> "$D/$N.log"
while :; do
  i=$((i+1)); A="$D/$N.attempt"; : > "$A"
  env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo cargo --store=shared --configuration=release -- build --offline --target "$T" --manifest-path "$M" "$@" --message-format short 2>&1 | tee -a "$A" >> "$D/$N.log"
  rc=${PIPESTATUS[0]}
  [ $rc -eq 0 ] && break
  if grep -q "cannot update the lock file" "$A" && [ $L -lt 5 ]; then L=$((L+1)); echo "[lock refresh $L $(date -u +%FT%TZ)]" >> "$D/$N.log"; env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo cargo --store=shared --configuration=release -- update --workspace --manifest-path "$M" >> "$D/$N.log" 2>&1; continue; fi
  if grep -qE "path dependency has no manifest|Cannot find module|failed to read .*Cargo.toml|No such file or directory" "$A" && ! grep -qE "error\[E" "$A" && [ $T -lt 20 ]; then T=$((T+1)); echo "[transient $T $(date -u +%FT%TZ)]" >> "$D/$N.log"; sleep 60; continue; fi
  if ! grep -qE "error\[E|due to [0-9]+ previous error|couldn.t find file|cannot update the lock" "$A" && [ $i -lt 40 ]; then echo "[retry $i $(date -u +%FT%TZ)]" >> "$D/$N.log"; sleep 20; continue; fi
  break
done
echo "exit $rc attempts $i seconds $(($(date +%s)-S)) end $(date -u +%FT%TZ)" >> "$D/$N.log"
echo "$N $rc" >> "$D/summary.txt"
