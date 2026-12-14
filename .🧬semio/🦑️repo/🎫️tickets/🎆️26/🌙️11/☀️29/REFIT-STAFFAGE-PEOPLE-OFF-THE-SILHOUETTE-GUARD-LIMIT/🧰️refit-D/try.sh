#!/bin/zsh
# 🧪️ One round of the refit of a person on the catalog file of this moment: try.sh <id> [scales] applies `ops/<id>.json` of this folder (`refit.ts`) and writes the trial copy `$GEN/try/<id>.json` with the digest of its base; it prints the clusters above 75 % of the limit of the named scales (default none), the hard findings and the group tier of the gate over every subject, and guard, `validateAsset` and sweep.
source "${0:A:h}/env.sh"
a="$1"; mkdir -p "$GEN/try" "$GEN/tight/try"; f="$(ls "$C"/*/"$a"/🔣️.json)"; t="$GEN/try/$a.json"
shasum -a 256 < "$f" | cut -c1-16 > "$GEN/try/$a.base"; rm -f "$t"
zsh "$A/run.sh" "$D/refit.ts" "$a" --ops "$D/ops/$a.json" --out "$t" > "$GEN/try/$a.tool.txt" 2>&1; grep -E "REFUSED|rror" "$GEN/try/$a.tool.txt" | cut -c1-400
grep -q "REFUSED" "$GEN/try/$a.tool.txt" && { rm -f "$t"; echo "$a: an op was refused, no trial copy"; exit 1; }
[[ -s "$t" ]] || { echo "$a: nothing changed, no trial copy"; exit 1; }
echo "trial copy $(shasum -a 256 < "$t" | cut -c1-16) of base $(cat "$GEN/try/$a.base")"
for s in ${=2}; do for v in elevation front plan; do
  timeout 300 zsh "$A/run.sh" F:where.ts "$t" $s $v 0.75 > "$GEN/tight/try/$a-$s-$v.txt" 2>&1
done; done
[[ -n "$2" ]] && python3 "$A/brief.py" "$GEN/tight/try" "$a"
(cd "$T" && timeout 1500 "$B" "$M/gate.ts" "$t" --soft > "$GEN/try/$a.gate.txt" 2>&1); grep -E "HARD|hard findings|reported" "$GEN/try/$a.gate.txt" | cut -c1-260
(cd "$S/📦️packages/🟦️typescript" && timeout 900 "$B" "$M/measure.ts" "$t") > "$GEN/try/$a.measure.txt" 2>&1; grep -vE "^Run " "$GEN/try/$a.measure.txt" | cut -c1-300
