#!/bin/zsh
# 🗺️ Where views of a person or trial copy come within 75 % of the largest distance the guard allows (`where.ts` of the finish folder, one light process per view): tight.sh <id|file.json> <scales> [views] writes `$GEN/tight/try/<id>-<scale>-<view>.txt` and prints the clusters (`brief.py` of lane A).
source "${0:A:h}/env.sh"
a="$1"; n="${${a:t}%.json}"; mkdir -p "$GEN/tight/try"
for s in ${=2}; do for v in ${=3:-elevation front plan}; do
  timeout 300 zsh "$A/run.sh" F:where.ts "$a" $s $v 0.75 > "$GEN/tight/try/$n-$s-$v.txt" 2>&1
done; done
python3 "$A/brief.py" "$GEN/tight/try" "$n"
