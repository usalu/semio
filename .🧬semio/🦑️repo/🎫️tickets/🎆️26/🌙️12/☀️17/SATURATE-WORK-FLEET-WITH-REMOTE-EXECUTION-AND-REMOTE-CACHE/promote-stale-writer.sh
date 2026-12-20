#!/bin/bash
# Retries the tools promotion until the promotion lock is obtained (another agent's promotion may hold it).
cd "$(git rev-parse --show-toplevel)" || exit 2
LOG="$(dirname "${BASH_SOURCE[0]}")/🗑️generated/promote-stale-writer.log"; : > "$LOG"
for attempt in $(seq 1 40); do
  SEMIO_REPO_SEAL=promote env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo doctor --only=tools --language=en >> "$LOG" 2>&1
  code=$?; echo "attempt $attempt exit $code" >> "$LOG"
  [ $code -eq 0 ] && { echo "exit 0" >> "$LOG"; exit 0; }
  grep -q "Not promoted" <(tail -5 "$LOG") || { echo "exit $code" >> "$LOG"; exit $code; }
  sleep 5
done
echo "exit 1" >> "$LOG"
