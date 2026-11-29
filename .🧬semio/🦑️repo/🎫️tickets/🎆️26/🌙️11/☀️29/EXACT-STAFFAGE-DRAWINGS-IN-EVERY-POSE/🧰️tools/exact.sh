#!/bin/zsh
# 🎯️ `exact.ts` and then the guard in every pose (`poses.ts`) for assets, one process per asset and scale inside the grant of its caller: exact.sh <label> <id | file.json>… writes `$GEN/<label>/exact-<id>.txt` and `$GEN/<label>/poses-<id>.txt`.
source "${0:A:h}/env.sh"
d="$GEN/$1"; mkdir -p "$d"; shift
for a in "$@"; do
  n="${${a:t}%.json}"; : > "$d/exact-$n.txt"; : > "$d/poses-$n.txt"
  for s in 500 200 100 50; do timeout 2400 zsh "$X/run.sh" exact.ts "$a" --scales $s >> "$d/exact-$n.txt" 2>&1; done
  for s in 500 200 100 50; do timeout 2400 zsh "$X/run.sh" "$F/poses.ts" "$a" --scales $s >> "$d/poses-$n.txt" 2>&1; done
done
