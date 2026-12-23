#!/bin/sh
# 🥇️ Keeps the waiting memory request of one command first in the queue until it is granted. Usage: keep-build-first.sh <text in its command line> [minutes]
end=$(( $(date +%s) + ${2:-40} * 60 ))
while [ "$(date +%s)" -lt "$end" ]; do
  status=$(repo --language=en capacity status 2>/dev/null)
  running=0
  for row in $(printf '%s\n' "$status" | sed -n 's/^\[capacity\]   \(running\|waiting\) \([^ ]*\) command:.*pid \([0-9]*\).*/\1,\2,\3/p;s/^\[capacity\]   running \([^ ]*\) command:.*pid \([0-9]*\).*/running,\1,\2/p;s/^\[capacity\]   waiting \([^ ]*\) command: wants.*pid \([0-9]*\).*/waiting,\1,\2/p'); do
    state=${row%%,*}; rest=${row#*,}; key=${rest%%,*}; pid=${rest#*,}
    ps -o command= -p "$pid" 2>/dev/null | grep -qF "$1" || continue
    if [ "$state" = running ]; then running=1; else repo --language=en scheduler prioritize "$key" >/dev/null 2>&1; fi
  done
  [ "$running" = 1 ] && { echo "$(date +%T) granted"; exit 0; }
  sleep 10
done
echo "$(date +%T) not granted"
exit 1
