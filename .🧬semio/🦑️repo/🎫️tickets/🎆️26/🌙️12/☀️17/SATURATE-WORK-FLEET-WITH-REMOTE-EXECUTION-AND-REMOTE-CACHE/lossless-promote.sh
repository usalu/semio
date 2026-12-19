#!/bin/bash
cd /Users/ueli/Documents/semio
G="$(dirname "$0")/🗑️generated/handover"
mkdir -p "$G"
for try in 1 2 3 4 5 6; do
  SEMIO_REPO_SEAL=promote env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo doctor --only=tools --language=en > "$G/promote-$try.log" 2>&1
  rc=$?
  echo "try $try exit $rc" >> "$G/promote.status"
  [ $rc = 0 ] && break
  grep -q "lock" "$G/promote-$try.log" || break
  sleep 20
done
