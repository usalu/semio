#!/bin/sh
# 🔁️ One reading of the four opened workers and the comparison with the first. Usage: sh lifting-reading.sh <HHMM to wait for> <name>
D="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; L="$D/lifting-2026-12-29"; worst=0
while [ "$(date +%H%M)" -lt "$1" ]; do sleep 15; done
for o in g1-m07 g1-m10 g1-m16 g1-m21; do
  c=3; for t in 1 2 3; do python3 -I "$D/publication-proof.py" read $o "$L/$2-$o.json" > "$L/$2-$o.txt" && { c=0; break; }; done
  if [ $c -eq 0 ]; then python3 -I "$D/publication-proof.py" compare "$L/before-$o.json" "$L/$2-$o.json" > "$L/$2-$o.compare.txt"; c=$?; tail -2 "$L/$2-$o.compare.txt" | cut -c1-230; else echo "$o NOT READ WHOLE"; fi
  echo "$o: $c (0 nothing, 1 NOT EXPLAINED, 2 renewed from live, 3 not read) $(date +%H:%M:%S)"; [ $c -eq 1 ] && worst=1; [ $c -eq 3 ] && [ $worst -eq 0 ] && worst=3
done
echo "$2: worst $worst"; exit $worst
