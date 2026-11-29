#!/bin/zsh
# 🪶️ The light proof of the trial copy `$GEN/try/<id>.json` inside the grant of its caller: the silhouette guard, `validateAsset` and the three-views sweep (`MR/measure.ts`) and the check CLI on the file; `$GEN/light/<id>.txt` ends in `LIGHT PROOF <id>: PASS` with the digest of the copy only when all four are clean. light.sh <id>
source "${0:A:h}/env.sh"
a="$1"; f="$GEN/try/$a.json"; o="$GEN/light/$a.txt"; mkdir -p "$GEN/light"
(cd "$S/📦️packages/🟦️typescript" && timeout 3000 "$B" "$M/measure.ts" "$f") > "$o" 2>&1
(cd "$S" && timeout 3000 "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "$f") > "$GEN/light/$a-check.log" 2>&1; c=$?
echo "check: exit $c $(grep -m1 -E '^(✓|✗)' "$GEN/light/$a-check.log" | cut -c1-160)" >> "$o"
echo "copy sha-256 $(shasum -a 256 < "$f" | cut -c1-16)" >> "$o"
if grep -q "silhouette: OK" "$o" && grep -q "validate: 0 issues" "$o" && grep -q "three-views sweep: 0 findings" "$o" && [[ $c == 0 ]]; then echo "LIGHT PROOF $a: PASS" >> "$o"; else echo "LIGHT PROOF $a: FAIL" >> "$o"; fi
tail -1 "$o"
