#!/bin/sh
# 🧪️ Runs the preview-eval package laws, retrying while a concurrent manifest edit leaves the workspace lock stale; usage: preview-eval-laws-retry.sh LOGNAME FILTER
cd "$(dirname "$0")/../../../../../../.." || exit 1
T="$(pwd)/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️09/PROCEDURAL-3D-END-TO-END"
n=0
while [ $n -lt 30 ]; do
  n=$((n+1))
  SEMIO_LANGUAGE=en python3 "$T/run-preview-eval-laws.py" -- "$2" --nocapture --test-threads=1 > "$T/🗑️generated/$1.log" 2>&1
  code=$?
  grep -qE "cannot update the lock file|BUILD_SOURCE|No space left|failed to parse manifest|failed to load" "$T/🗑️generated/$1.log" || break
  sleep 120
done
echo "exit $code attempts $n" >> "$T/🗑️generated/$1.log"
