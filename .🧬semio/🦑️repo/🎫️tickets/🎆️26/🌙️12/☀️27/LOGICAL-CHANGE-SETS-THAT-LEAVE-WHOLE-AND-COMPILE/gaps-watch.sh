#!/bin/sh
# usage: gaps-watch.sh ; every five minutes: manifest-gaps.py and module-gaps.py (24 h); prints each gap once when it has stood in two looks in a row (a set may still be arriving) and says when it is closed. Every ten minutes also name-gaps-2.py over the Rust files of the last three hours: constants, variants, functions and imports nobody defines; there a gap that is gone may only have left the three hours, so nothing is said. For module gaps the cure is bring-modules.py <sender>. Waits while the mark `quiet` lies there. Reads live and the journals only.
C="$(cd "$(dirname "$0")" && pwd)"; G="$C/🗑️generated"; Q="$HOME/.local/share/semio/hub-slots/quiet"; export LC_ALL=C
look() { A="$G/$1.last"; K="$G/$1.known"; N="$G/$1.now"; touch "$A" "$K"; shift; n="$1"; shift
  nice -n 5 python3 -I "$C/$n" "$@" > "$G/$n.txt" 2> "$G/$n.err"; r=$?
  if [ $r -le 1 ] && head -1 "$G/$n.txt" | grep -q ' gaps in '; then sed 1d "$G/$n.txt" | cut -c13- | sort -u > "$N"
    comm -12 "$A" "$N" | comm -23 - "$K" | sed "s/^/$(date +%T) GAP /"; comm -23 "$K" "$N" | sed "s/^/$(date +%T) CLOSED /"
    comm -12 "$A" "$N" > "$K.new"; mv "$K.new" "$K"; mv "$N" "$A"
  else echo "$(date +%T) Error: no answer of $n, exit $r: $(tail -1 "$G/$n.err" | cut -c1-160)"; fi; }
while :; do
  while [ -e "$Q" ]; do sleep 10; done
  look taxonomy taxonomy-gaps.py; look channel channel-gaps.py; look manifests manifest-gaps.py; look modules module-gaps.py 24; round=$(( (round+1) % 2 )); [ $round = 1 ] && look names name-gaps-2.py 180 | grep -v ' CLOSED '; sleep 300
done
