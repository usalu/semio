#!/bin/zsh
# 🗺️ Where every tight distance check of a guard folder lies, inside the grant of its caller, resumable: where-all.sh <label of guard.sh> [share] reads the checks `margins.py` lists (largest boundary distance above `share`, default 0.97, of its limit) and writes `where.ts` of each (threshold 0.85 of the limit, no pictures) to `$GEN/where/<id>-<scale>-<view>.txt`.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/where"
python3 "$F/margins.py" "$GEN/$1" "${2:-0.97}" | tail -n +2 | python3 -c '
import re, sys
for line in sys.stdin:
    name, rest = line.strip().split(": ", 1)
    for scale, view in re.findall(r"1:(\d+) (elevation|front|plan) distance", rest): print(name, scale, view)
' | while read a s v; do
  o="$GEN/where/$a-$s-$v.txt"; [[ -s "$o" ]] && continue
  timeout 600 zsh "$F/run.sh" where.ts "$a" "$s" "$v" 0.85 > "$o" 2>&1
done
