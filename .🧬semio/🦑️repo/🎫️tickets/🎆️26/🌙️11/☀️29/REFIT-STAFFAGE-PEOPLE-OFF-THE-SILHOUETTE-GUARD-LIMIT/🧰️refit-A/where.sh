#!/bin/zsh
# 🗺️ Where every distance check of a guard folder above a share of its limit lies (`where.ts` of the finish folder, threshold 0.6 of the limit, no pictures): where.sh <label of guard.sh> <share> <id>… writes `$GEN/where/<label>/<id>-<scale>-<view>.txt`.
source "${0:A:h}/env.sh"
l="$1"; sh="$2"; shift 2; mkdir -p "$GEN/where/$l"
for a in "$@"; do
  mkdir -p "$GEN/tmp-$l-$a"; cp "$GEN/$l/guard-$a.txt" "$GEN/tmp-$l-$a/"
  python3 "$F/margins.py" "$GEN/tmp-$l-$a" "$sh" | tail -n +2 | python3 -c '
import re, sys
for line in sys.stdin:
    name, rest = line.strip().split(": ", 1)
    for scale, view in re.findall(r"1:(\d+) (elevation|front|plan) distance", rest): print(name, scale, view)
' | while read n s v; do
    o="$GEN/where/$l/$n-$s-$v.txt"; [[ -s "$o" ]] && continue
    timeout 600 zsh "$A/run.sh" F:where.ts "$n" "$s" "$v" 0.6 > "$o" 2>&1
  done
  rm -rf "$GEN/tmp-$l-$a"
done
