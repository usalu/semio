#!/bin/zsh
# 📋️ The cheap table of the takeover, per person on the catalog file of this moment, one after the other inside the grant of its caller: table.sh <id>… writes `$GEN/table/<id>.txt` headed by the digest of the file with the unrounded shares of `exact.ts` (the guard's distance per view and scale against its limit), the guard itself with `validateAsset` and the three-views sweep (`MR/measure.ts`) and the verdict of the check CLI, then whether the file still has that digest; a person whose table is complete for the digest of this moment is skipped.
source "${0:A:h}/env.sh"
d="$GEN/table"; mkdir -p "$d"
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"; o="$d/$a.txt"; h="$(shasum -a 256 < "$f" | cut -c1-16)"
  grep -qs "^table .* sha-256 $h," "$o" && grep -q "^same file at the end: yes" "$o" && continue
  echo "table of $(date +%F\ %H:%M), sha-256 $h, $(wc -c < "$f" | tr -d ' ') bytes" > "$o"
  timeout 1200 zsh "$A/run.sh" "$D/exact.ts" "$a" >> "$o" 2>&1
  (cd "$S/📦️packages/🟦️typescript" && timeout 1200 "$B" "$M/measure.ts" "$a") 2>&1 | grep -E "silhouette:|validate:|sweep:" | cut -c1-300 >> "$o"
  (cd "$S" && timeout 3000 "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a") > "$d/$a-check.log" 2>&1; echo "check: exit $? $(sed -E 's/\x1b\[[0-9;]*m//g' "$d/$a-check.log" | grep -m1 -E '^(✓|✗)' | cut -c1-160)" >> "$o"
  sed -E 's/\x1b\[[0-9;]*m//g' "$d/$a-check.log" | grep -E "residual|suitability-|rror" | cut -c1-300 >> "$o"
  echo "same file at the end: $([[ "$(shasum -a 256 < "$f" | cut -c1-16)" == "$h" ]] && echo yes || echo NO)" >> "$o"
  echo "$a: $(grep -c -E 'largest share .* WITHIN|silhouette: OK|validate: 0 issues|sweep: 0 findings|^check: exit 0 ✓|^same file at the end: yes' "$o") of 6"
done
