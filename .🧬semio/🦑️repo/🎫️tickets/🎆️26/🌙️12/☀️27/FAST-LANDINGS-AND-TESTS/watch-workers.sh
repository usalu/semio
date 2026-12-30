#!/bin/sh
# 🔁️ Asks every few minutes which workers run the text of a landed stage, until all do. Usage: sh watch-workers.sh <stage> <minutes between> <origin>...
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; stage=$1; every=$2; shift 2; left="$*"
for turn in 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16; do
  out=$(python3 -I "$T/worker-has-stage.py" "$stage" $left 2>&1); echo "== $(date +%H:%M:%S)"; echo "$out" | cut -c1-300
  for have in $(echo "$out" | sed -n 's/^has it: //p'); do left=$(echo " $left " | sed "s/ $have / /; s/^ *//; s/ *$//"); done
  [ -z "$left" ] && { echo ALL; exit 0; }
  [ "$(echo $left | wc -w)" -le 0 ] && { echo "left: $left"; exit 3; }
  sleep $((every * 60))
done
echo "left: $left"; exit 3
