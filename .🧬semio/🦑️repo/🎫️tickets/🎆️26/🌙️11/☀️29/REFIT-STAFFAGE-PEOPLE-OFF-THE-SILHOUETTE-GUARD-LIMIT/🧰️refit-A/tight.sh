#!/bin/zsh
# 🗺️ Where every view of people comes within a share of the largest distance the guard allows (`where.ts` of the finish folder, one light process per view, one after the other): tight.sh <label> <share> <id|file.json>… writes `$GEN/tight/<label>/<id>-<scale>-<view>.txt` and prints the first line of each.
source "${0:A:h}/env.sh"
l="$1"; sh="$2"; shift 2; mkdir -p "$GEN/tight/$l"
for a in "$@"; do
  n="${${a:t}%.json}"
  for s in 50 100 200 500; do for v in elevation front plan; do
    timeout 300 zsh "$A/run.sh" F:where.ts "$a" $s $v "$sh" > "$GEN/tight/$l/$n-$s-$v.txt" 2>&1
    head -1 "$GEN/tight/$l/$n-$s-$v.txt" | cut -c1-200
  done; done
done
