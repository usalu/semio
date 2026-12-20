#!/bin/bash
# Builds and publishes the native daemon (set-gate time share and aside steps) through the repo install; retries when a peer's half edit breaks the frozen copy.
cd "$(git rev-parse --show-toplevel)" || exit 2
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LOG="$HERE/🗑️generated/install-backlog.log"; : > "$LOG"
for attempt in 1 2 3; do
  env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo run repo-mcp:install --language=en >> "$LOG" 2>&1
  code=$?; echo "attempt $attempt exit $code" >> "$LOG"
  [ $code -eq 0 ] && { echo "exit 0" >> "$LOG"; exit 0; }
  sleep 60
done
echo "exit 1" >> "$LOG"; exit 1
