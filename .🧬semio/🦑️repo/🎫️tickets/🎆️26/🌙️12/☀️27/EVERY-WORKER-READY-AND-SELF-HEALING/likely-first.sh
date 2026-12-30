#!/bin/zsh
# Stops the slow comparison of one worker, compares its likely own edits first (smallest first), then everything else. Reads the worker only. Usage: likely-first.sh <m06> <folder of the slow run>

T="${0:A:h}"; cd /Users/ueli/Documents/semio || exit 2; S="$HOME/.local/share/semio"; m=$1; : > "$S/$2/STOP"
while pgrep -f "side-by-side.py g1-$m " >/dev/null; do sleep 2; done
for k in own rest; do d="$S/$m-unpublished-likely-$k-2026-12-29"; mkdir -p "$d"
 SMALL_FIRST=1 ORDER=0,1,2 WALK="$S/$m-likely-$k.json" nice -n 5 python3 -I "$T/worker-unpublished-side-by-side.py" g1-$m "" "$d" > "$d/whole.log" 2>&1
 echo "$(date +%T) $m $k exit $? $(tail -1 "$d/whole.log" | cut -c1-260)"; python3 -I "$T/unsealed-export.py" $m; done
