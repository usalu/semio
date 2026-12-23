#!/bin/zsh
# 🧹️ Frees memory that waiting builds need: stops the graph service once no task uses it (it reserves 1.5 GB for good and starts again on demand)
# and restarts the replica daemon cleanly when it has grown past 2.6 GB, at most every 40 minutes (it reads about 1.9 GB again within two minutes).
# Usage: memory-caretaker.sh
cd /Users/ueli/Documents/semio; export SEMIO_LANGUAGE=en LC_ALL=en_US.UTF-8; here=${0:A:h}; idle=0 last=0
backup=~/.cache/semio-backup-20261222/replica-caretaker
while :; do
  if repo capacity status 2>/dev/null | grep -q 'running .* interactive-service'; then
    if ps -axwwo command= | grep -av grep | grep -qaE '/repo (run|run-many|affected|exec|test) '; then idle=0; else idle=$((idle+1)); fi
    [ $idle -ge 2 ] && { repo service host stop >/dev/null 2>&1; echo "$(date +%T) graph service stopped"; idle=0; }
  fi
  pid=$(pgrep -f 'native/repo replica run' | head -1); now=$(date +%s)
  if [ -n "$pid" ] && [ $((now-last)) -gt 2400 ]; then
    size=$(top -l 1 -pid $pid -stats mem | tail -1 | tr -d ' +-'); megabytes=${size%M}
    [[ $size == *G ]] && megabytes=$(( ${size%G} * 1024 ))
    [[ $megabytes == <-> ]] && [ $megabytes -gt 2600 ] && { echo "$(date +%T) replica ${megabytes} MB: $(sh "$here/restart-replica.sh" $backup | tail -1)"; last=$now; }
  fi
  sleep 120
done
