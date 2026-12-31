#!/bin/sh
# usage: relief-swap.sh ; ends the running relief.py when its present visit is over (its children are gone and no landing runs) and starts the present text once, detached, for 24 hours. Used once, 31 December, 05:42, for the exception of g1-m15 and g1-m03.
C="$(cd "$(dirname "$0")" && pwd)"; cd "$C" || exit 9; o=$(pgrep -f "relief.py 24" | head -1); i=0
while [ -n "$o" ] && pgrep -P "$o" > /dev/null; do i=$((i+1)); [ $i -gt 240 ] && { echo "the visit takes over 40 minutes, nothing swapped"; exit 3; }; sleep 10; done
[ -n "$o" ] && kill -TERM "$o"; sleep 2; pgrep -f "relief.py 24" > /dev/null && { echo "still there, nothing started"; exit 4; }
nohup nice -n 10 python3 -u -I relief.py 24 > 🗑️generated/relief.out 2>&1 < /dev/null &
sleep 5; echo "$(date +%T) swapped, pid $(pgrep -f 'relief.py 24' | head -1)"; tail -3 relief.log | cut -c1-500
