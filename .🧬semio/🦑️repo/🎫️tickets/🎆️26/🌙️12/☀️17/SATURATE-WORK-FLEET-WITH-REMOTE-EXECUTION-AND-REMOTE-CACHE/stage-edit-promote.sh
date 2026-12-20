#!/bin/bash
cd "$(dirname "$0")/../../../../../../.." || exit 2
out="$(dirname "$0")/🗑️generated/stage-edit"
mkdir -p "$out"
for n in 1 2 3 4 5 6 7 8; do
  SEMIO_REPO_SEAL=promote env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo doctor --only=tools --language=en > "$out/promote-r$n.log" 2>&1
  code=$?
  echo "attempt $n exit $code $(date -u +%H:%M:%S)" >> "$out/promote.status"
  [ "$code" = 0 ] && exit 0
  sleep 45
done
exit 1
