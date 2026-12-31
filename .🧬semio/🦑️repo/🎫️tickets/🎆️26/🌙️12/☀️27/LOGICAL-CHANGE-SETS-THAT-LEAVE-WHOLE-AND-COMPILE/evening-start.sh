#!/bin/sh
# usage: evening-start.sh ; 30 December: starts the relief at 21:00 by the clock, and the watchers once the relief visits its second machine and the middle publish of the five machines that move together (last two full ten-minute rows) is not more than 15 % above the two rows before 21:00. Says why when it does not. Nothing starts while the mark `quiet` lies there.
C="$(cd "$(dirname "$0")" && pwd)"; Q="$HOME/.local/share/semio/hub-slots/quiet"
while [ "$(date +%H%M)" -lt 2100 ]; do sleep 10; done; while [ -e "$Q" ]; do sleep 10; done
mid(){ python3 -I "$C/round-times.py" bins | awk '$NF ~ /^[0-9]+$/' | tail -"$1" | head -2 | awk '{s+=$NF;n++} END{print n?int(s/n):0}'; }
before=$(mid 2); echo "$(date +%T) relief starts, publish of the five before: $before s"; sh "$C/again.sh" relief
O="$C/🗑️generated/free-watch.out"; n=$(grep -c 'worked on again' "$O")
while [ "$(grep -c 'worked on again' "$O")" -lt $((n+2)) ]; do sleep 20; done
while :; do now=$(mid 2); [ "$now" -le $((before*115/100)) ] && break; echo "$(date +%T) watchers wait: $now s against $before"; sleep 600; done
echo "$(date +%T) watchers start: $now s against $before"; sh "$C/again.sh" watchers
