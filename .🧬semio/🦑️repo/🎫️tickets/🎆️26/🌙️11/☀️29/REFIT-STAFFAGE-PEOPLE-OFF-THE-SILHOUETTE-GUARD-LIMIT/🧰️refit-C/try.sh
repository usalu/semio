#!/bin/zsh
# 🧪️ One round of the closing refit of a person on the catalog file of this moment (never on a backup, so the motion work of 26/12/02 stays): try.sh <id> [scales] makes the trial copy `$GEN/try/<id>.json` with the digest of its base in three steps: the recipe of lane B when `recipes-b.txt` names the person (`🧰️refit-B/people/<id>.json`, the people lane B did not land), `unbody.ts` when `unbody.txt` names it (every `body` shape redrawn as its solids one by one), then `ops/<id>.json` with `refit.ts` of lane A when that file exists. It prints the clusters above 75 % of the limit of the named scales (default none), the hard findings of the gate over every subject and guard, `validateAsset` and sweep.
source "${0:A:h}/env.sh"
a="$1"; mkdir -p "$GEN/try" "$GEN/tight/try"; f="$(ls "$C"/*/"$a"/🔣️.json)"; t="$GEN/try/$a.json"
shasum -a 256 < "$f" | cut -c1-16 > "$GEN/try/$a.base"
in="$f"; rm -f "$t" "$GEN/try/$a.b.json" "$GEN/try/$a.u.json"; : > "$GEN/try/$a.tool.txt"
if grep -qx "$a" "$X/recipes-b.txt"; then
  FB="${A:h}/🧰️refit-B"; zsh "$FB/outline.sh" "$a" > "$GEN/try/$a.outline.txt" 2>&1
  zsh "$FB/run.sh" refit.ts "$a" --out "$GEN/try/$a.b.json" > "$GEN/try/$a.recipe.txt" 2>&1; grep -E "by hand|rror" "$GEN/try/$a.recipe.txt" | cut -c1-300
  [[ -s "$GEN/try/$a.b.json" ]] && in="$GEN/try/$a.b.json"
fi
if grep -qx "$a" "$X/unbody.txt"; then
  zsh "$A/run.sh" "$X/unbody.ts" "$in" --out "$GEN/try/$a.u.json" > "$GEN/try/$a.unbody.txt" 2>&1; tail -2 "$GEN/try/$a.unbody.txt" | head -1 | cut -c1-200; grep -E "rror" "$GEN/try/$a.unbody.txt" | cut -c1-300
  [[ -s "$GEN/try/$a.u.json" ]] && in="$GEN/try/$a.u.json"
fi
if [[ -f "$X/ops/$a.json" ]]; then
  zsh "$A/run.sh" refit.ts "$a" --in "$in" --ops "$X/ops/$a.json" --out "$t" > "$GEN/try/$a.tool.txt" 2>&1; grep -E "REFUSED|rror" "$GEN/try/$a.tool.txt" | cut -c1-300
  grep -q "REFUSED" "$GEN/try/$a.tool.txt" && { rm -f "$t"; echo "$a: an op was refused, no trial copy"; exit 1; }
fi
[[ -s "$t" ]] || { [[ "$in" != "$f" ]] && cp "$in" "$t"; }
[[ -s "$t" ]] || { echo "$a: nothing changed, no trial copy"; exit 1; }
echo "trial copy $(shasum -a 256 < "$t" | cut -c1-16) of base $(cat "$GEN/try/$a.base")"
for s in ${=2}; do for v in elevation front plan; do
  timeout 300 zsh "$A/run.sh" F:where.ts "$t" $s $v 0.75 > "$GEN/tight/try/$a-$s-$v.txt" 2>&1
done; done
[[ -n "$2" ]] && python3 "$A/brief.py" "$GEN/tight/try" "$a"
(cd "$T" && timeout 1500 "$B" "$M/gate.ts" "$t" --soft > "$GEN/try/$a.gate.txt" 2>&1); grep -E "HARD|hard findings" "$GEN/try/$a.gate.txt" | cut -c1-330
(cd "$S/📦️packages/🟦️typescript" && timeout 900 "$B" "$M/measure.ts" "$t") > "$GEN/try/$a.measure.txt" 2>&1; grep -vE "^Run " "$GEN/try/$a.measure.txt" | cut -c1-300
