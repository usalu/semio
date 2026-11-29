#!/bin/zsh
# 🗺️ Where every distance check of guard files above a share of its limit lies (`where.ts` of the finishing lane, threshold 0.6 of the limit, pictures of the three worst clusters), inside the grant of its caller, resumable: where.sh <label of guard.sh> <share> <id>… writes `$GEN/where-<label>/<id>-<scale>-<view>.txt`. An id may be a trial copy `$GEN/try/<id>.json` when the label is `try`.
source "${0:A:h}/env.sh"
l="$1"; sh="$2"; shift 2; o="$GEN/where-$l"; mkdir -p "$o"
for a in "$@"; do
  t="$GEN/tmp-$l-$a"; mkdir -p "$t"; cp "$GEN/$l/guard-$a.txt" "$t/"
  src="$a"; [[ "$l" == try* ]] && src="$GEN/try/$a.json"
  python3 "$F/margins.py" "$t" "$sh" | tail -n +2 | python3 -c '
import re, sys
for line in sys.stdin:
    name, rest = line.strip().split(": ", 1)
    for scale, view in re.findall(r"1:(\d+) (elevation|front|plan) distance", rest): print(scale, view)
' | while read s v; do
    f="$o/$a-$s-$v.txt"; [[ -s "$f" ]] && continue
    timeout 600 zsh "$FB/run.sh" "$F/where.ts" "$src" "$s" "$v" 0.6 "$o/png" 3 > "$f" 2>&1
  done
  rm -rf "$t"
done
