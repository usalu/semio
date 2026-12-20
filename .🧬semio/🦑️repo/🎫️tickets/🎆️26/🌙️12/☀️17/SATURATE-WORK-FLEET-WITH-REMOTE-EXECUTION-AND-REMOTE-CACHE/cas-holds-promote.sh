#!/bin/sh
# Retry loop for the promotion of the cas holds fix; log in 🗑️generated/cas-holds/promote.log
cd "$(dirname "$0")/../../../../../../.." || exit 1
LOG="$(dirname "$0")/🗑️generated/cas-holds/promote.log"
for attempt in 1 2 3 4 5 6; do
  echo "attempt $attempt $(date -u +%T)" >> "$LOG"
  if SEMIO_REPO_SEAL=promote env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo doctor --only=tools --language=en >> "$LOG" 2>&1; then echo "promoted" >> "$LOG"; exit 0; fi
  sleep 20
done
exit 1
