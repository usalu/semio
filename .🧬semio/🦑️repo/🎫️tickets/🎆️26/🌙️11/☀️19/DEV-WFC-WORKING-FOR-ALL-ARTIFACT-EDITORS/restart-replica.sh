#!/bin/sh
# 🔄️ Stops the local replica daemon with SIGTERM, its documented clean stop; its boot stage starts it again and it reads the backlog first.
# Usage: sh restart-replica.sh <backup folder>
set -eu
pid=$(pgrep -f 'native/repo replica run' | head -1)
[ -n "$pid" ] || { echo "no replica daemon runs"; exit 1; }
mkdir -p "$1"
cp -p .cache/f/state.ckp .cache/f/replica-cut.json "$1/"
[ ! -e .cache/f/boot/rebaseline.json ] || { echo "rebaseline marker present, not restarting"; exit 1; }
kill -TERM "$pid"
for second in $(seq 1 60); do
  kill -0 "$pid" 2>/dev/null || { echo "$(date +%T) stopped $pid"; exit 0; }
  sleep 1
done
echo "$pid still runs after 60 s, nothing forced"
exit 2
