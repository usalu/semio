#!/usr/bin/env bash
# 🛝️ Restores the layout manifests and starts the playground, again after each failed build, up to $2 times. Usage: serve-layout-playground.sh <log-prefix> <attempts>
cd "$(git rev-parse --show-toplevel)" || exit 1
ticket="$(dirname "$0")"
for attempt in $(seq 1 "$2"); do
  python3 "$ticket/restore-layout-manifests.py"
  log="$1-$attempt.txt"
  SEMIO_OFFLOAD=never repo dev playground layout react prototype --source-cut > "$log" 2>&1
  echo "attempt $attempt ended: exit $?"
  grep -qE "https?://127\.0\.0\.1:[0-9]+" "$log" && exit 0
done
exit 1
