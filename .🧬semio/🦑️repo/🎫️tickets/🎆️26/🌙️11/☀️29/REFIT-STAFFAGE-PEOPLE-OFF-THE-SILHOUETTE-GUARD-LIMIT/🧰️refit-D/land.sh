#!/bin/zsh
# 🛬️ The write of a trial copy: land.sh <id> refuses unless the gate of `$GEN/try/<id>.json` has no hard finding, its measure of `try.sh` is clean (guard OK, 0 `validateAsset` issues, 0 sweep findings) with every distance check at most 75 % of its limit (`margins.py`), the check CLI passes on the copy and the catalog file still is the base of the copy; then it copies the trial copy over the catalog file (first write: backup in `$GEN/backup`) and writes `$GEN/landed/<id>.txt`.
source "${0:A:h}/env.sh"
a="$1"; f="$(ls "$C"/*/"$a"/🔣️.json)"; t="$GEN/try/$a.json"; m="$GEN/try/$a.measure.txt"; mkdir -p "$GEN/landed" "$GEN/backup" "$GEN/try/m-$a"
[[ -s "$t" && "$m" -nt "$t" && "$GEN/try/$a.gate.txt" -nt "$t" ]] || { echo "$a: no fresh trial copy with its gate and measure, nothing written"; exit 1; }
grep -q "^hard findings: 0" "$GEN/try/$a.gate.txt" || { echo "$a: gate not clean, nothing written"; exit 1; }
grep -q "silhouette: OK" "$m" && grep -q "validate: 0 issues" "$m" && grep -q "three-views sweep: 0 findings" "$m" || { echo "$a: guard, validateAsset or sweep not clean, nothing written"; exit 1; }
cp "$m" "$GEN/try/m-$a/guard-$a.txt"; python3 "$D/margins.py" "$GEN/try/m-$a" | grep -q "^0 assets" || { echo "$a: a distance check is above 75 %, nothing written"; exit 1; }
(cd "$S" && timeout 3000 "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$t") > "$GEN/try/$a.check.txt" 2>&1 || { echo "$a: the check CLI fails on the copy, nothing written: $(grep -m1 -E '^(✓|✗)' "$GEN/try/$a.check.txt" | cut -c1-200)"; exit 1; }
now="$(shasum -a 256 < "$f" | cut -c1-16)"
[[ "$now" == "$(cat "$GEN/try/$a.base")" ]] || { echo "$a: the catalog file changed since the trial copy was made, nothing written"; exit 1; }
[[ -f "$GEN/backup/$a.json" ]] || cp "$f" "$GEN/backup/$a.json"
cat "$t" > "$f"
echo "$a: written $now -> $(shasum -a 256 < "$f" | cut -c1-16), $(wc -c < "$f" | tr -d ' ') bytes, $(date +%F\ %H:%M); $(grep -m1 -E '^(✓|✗)' "$GEN/try/$a.check.txt" | cut -c1-120)" | tee -a "$GEN/landed/$a.txt"
