#!/bin/zsh
# 🧪️ One round of the refit of a person: try.sh <id> [scales] applies `ops/<id>.json` to the catalog file, writes the trial copy `$GEN/try/<id>.json`, measures every view of the named scales (default all four) and prints the clusters above 75 % of the limit, then the hard findings of the gate over every subject (`MR/gate.ts`).
source "${0:A:h}/env.sh"
a="$1"; mkdir -p "$GEN/try" "$GEN/tight/try"
src=(); [[ -f "$GEN/backup/$a.json" ]] && src=(--in "$GEN/backup/$a.json")
zsh "$A/run.sh" refit.ts "$a" $src --out "$GEN/try/$a.json" | grep -E "REFUSED|written|unchanged|rror" || exit 1
for s in ${=2:-50 100 200 500}; do for v in elevation front plan; do
  timeout 300 zsh "$A/run.sh" F:where.ts "$GEN/try/$a.json" $s $v 0.75 > "$GEN/tight/try/$a-$s-$v.txt" 2>&1
done; done
python3 "$A/brief.py" "$GEN/tight/try" "$a"
(cd "$T" && timeout 900 "$B" "$M/gate.ts" "$GEN/try/$a.json" --soft > "$GEN/try/$a.gate.txt" 2>&1); grep -E "HARD|hard findings" "$GEN/try/$a.gate.txt" | cut -c1-330
(cd "$S/📦️packages/🟦️typescript" && timeout 600 "$B" "$M/measure.ts" "$GEN/try/$a.json") > "$GEN/try/$a.measure.txt" 2>&1; grep -E "silhouette:|validate:|sweep:|^   " "$GEN/try/$a.measure.txt" | cut -c1-260
