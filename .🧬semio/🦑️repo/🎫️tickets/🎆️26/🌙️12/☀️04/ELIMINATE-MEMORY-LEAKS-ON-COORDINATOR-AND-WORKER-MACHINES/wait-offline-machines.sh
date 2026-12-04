#!/bin/sh
# 🛰️ Waits up to $1 minutes for any machine named in $2 (default g1-m09) to publish memory.json again, then takes 7 fleet snapshots 5 min apart and prints the trend of the machines that came back.
cd "$(dirname "$0")" && mkdir -p 🗑️generated
O=/Users/Shared/semio-store/v1/origins; M="${2:-g1-m09}"; i=0; back=""
while [ $i -lt "${1:-180}" ] && [ -z "$back" ]; do
 for o in $M; do f=$O/$o/memory.json; [ -f "$f" ] && [ $(( $(date +%s) - $(stat -f %m "$f") )) -lt 300 ] && back="$back $o"; done
 [ -z "$back" ] && sleep 60; i=$((i+1))
done
[ -z "$back" ] && { echo "none of $M reported by $(date +%T)"; exit 0; }
echo "back at $(date +%T):$back"; rm -f 🗑️generated/fleet.jsonl
n=0; while [ $n -lt 7 ]; do python3 fleet-snapshot.py >/dev/null 2>&1; n=$((n+1)); [ $n -lt 7 ] && sleep 300; done
for o in $back; do python3 fleet-trend.py | grep "^$o"; done
