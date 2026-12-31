#!/bin/sh
# usage: gate-broken-watch.sh ; waits for the end of gate-real-m17.sh; if `broken` has not begun by 06:15 it ends that script, so that live-is-whole gets g1-m17. Never ends a job that runs.
C="$(cd "$(dirname "$0")" && pwd)"; L="$HOME/.local/share/semio/rce-logs/20261231/gate-broken.log"
while pgrep -f "gate-real-m17.sh" > /dev/null; do
  if [ "$(date +%H%M)" -ge 0615 ] && ! pgrep -f "one-job-past-a-mark.py g1-m17.*gate-broken" > /dev/null; then echo "$(date +%T) not begun, given back"; pkill -TERM -f "gate-real-m17.sh"; pkill -TERM -f "m17-sent.sh gate-broken"; pkill -TERM -f "start-when-free.py g1-m17 3000.*gate-broken"; pkill -TERM -f "first-free.py 60 .*gate-broken"; exit 3; fi
  sleep 5
done
date +%T; tail -3 "$L" | cut -c1-160; grep -aE "^error|EXIT|gate-probe" "$C/🗑️generated/gate-broken-check.log" | cut -c1-260 | head -10
