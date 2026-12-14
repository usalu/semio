#!/bin/zsh
# 🧪️ The gate and the measure of a trial copy that was not made by `refit.ts` (a hand edit such as `brake.py`), inside the grant of its caller: try-file.sh <id> expects `$GEN/try/<id>.json` with the digest of its base in `$GEN/try/<id>.base` and writes `$GEN/try/<id>.gate.txt` and `$GEN/try/<id>.measure.txt` as `try.sh` does, so `land.sh <id>` can write it.
source "${0:A:h}/env.sh"
a="$1"; t="$GEN/try/$a.json"; [[ -s "$t" && -s "$GEN/try/$a.base" ]] || { echo "$a: no trial copy"; exit 1; }
echo "trial copy $(shasum -a 256 < "$t" | cut -c1-16) of base $(cat "$GEN/try/$a.base")"
(cd "$T" && timeout 1500 "$B" "$M/gate.ts" "$t" --soft > "$GEN/try/$a.gate.txt" 2>&1); grep -E "HARD|hard findings|reported" "$GEN/try/$a.gate.txt" | cut -c1-260
(cd "$S/📦️packages/🟦️typescript" && timeout 900 "$B" "$M/measure.ts" "$t") > "$GEN/try/$a.measure.txt" 2>&1; grep -vE "^Run " "$GEN/try/$a.measure.txt" | cut -c1-300
