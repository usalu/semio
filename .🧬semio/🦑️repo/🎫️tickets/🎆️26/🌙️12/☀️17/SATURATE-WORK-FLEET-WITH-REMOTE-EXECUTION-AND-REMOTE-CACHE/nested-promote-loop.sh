#!/bin/sh
# 🚀️ Promotes the sealed snapshot until it lands (other agents hold the promotion lock most of the time).
T=$(cd "$(dirname "$0")" && pwd); G="$T/🗑️generated/nested"; mkdir -p "$G"; cd /Users/ueli/Documents/semio || exit 1
n=0
while [ $n -lt 12 ]; do
  n=$((n+1))
  SEMIO_REPO_SEAL=promote env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo doctor --only=tools --language=en > "$G/promote-$n.log" 2>&1
  code=$?; echo "try $n exit $code $(date +%H:%M:%S)" >> "$G/promote-loop.log"
  [ $code -eq 0 ] && break
  sleep 60
done
