#!/bin/zsh
# 🩺️ The proof chain of catalog files as they are, one person after the other inside the grant of its caller: prove.sh <id>… writes per person `$GEN/proof/<id>.txt`, headed by the digest of the file, with one line per check: the gate over every subject (`MR/gate.ts --soft`), the official scan (`🔎️scan.ts`), guard, `validateAsset` and three-views sweep (`MR/measure.ts`) with the largest share of a distance limit (`margins.py`), the check CLI and the matrix of the asset to its end (`📊️matrix.ts`, cells by status); the last line says whether the file still has the digest of the head. A person whose proof file is complete for the digest of this moment is skipped.
source "${0:A:h}/env.sh"
d="$GEN/proof"; mkdir -p "$d"
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"; o="$d/$a.txt"; h="$(shasum -a 256 < "$f" | cut -c1-16)"
  grep -qs "^proof .* sha-256 $h," "$o" && grep -q "^same file at the end: yes" "$o" && { echo "$a: proof of $h is there"; continue; }
  echo "proof of $(date +%F\ %H:%M), sha-256 $h, $(wc -c < "$f" | tr -d ' ') bytes" > "$o"
  (cd "$T" && timeout 3000 "$B" "$M/gate.ts" "$a" --soft > "$d/$a-gate.log" 2>&1); echo "gate exit $? $(tail -1 "$d/$a-gate.log" | cut -c1-200); group tier: $(grep -c '^    ' "$d/$a-gate.log") bone entries" >> "$o"
  (cd "$T" && timeout 3000 "$B" 🔎️scan.ts --language en "$a" > "$d/$a-scan.log" 2>&1); echo "scan exit $? $(tail -1 "$d/$a-scan.log" | cut -c1-200)" >> "$o"
  mkdir -p "$d/m-$a"; (cd "$S/📦️packages/🟦️typescript" && timeout 3000 "$B" "$M/measure.ts" "$a") > "$d/m-$a/guard-$a.txt" 2>&1; echo "measure exit $?" >> "$o"; grep -E "silhouette:|validate:|sweep:|bbox" "$d/m-$a/guard-$a.txt" | cut -c1-300 >> "$o"
  echo "distance: $(python3 "$D/margins.py" "$d/m-$a" | head -1)" >> "$o"
  (cd "$S" && timeout 3000 "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a") > "$d/$a-check.log" 2>&1; echo "check: exit $? $(grep -m1 -E '^(✓|✗)' "$d/$a-check.log" | cut -c1-160)" >> "$o"
  rm -rf "$GEN/matrix-$a"; s=$(date +%s); (cd "$T" && timeout ${MATRIX_TIMEOUT:-5400} "$B" 📊️matrix.ts --language en --out "$GEN/matrix-$a" --jobs 1 --fresh --assets "$a" > "$d/$a-matrix.log" 2>&1)
  echo "matrix exit $? $(grep '\[matrix\].*cells:' "$d/$a-matrix.log" | tail -1 | cut -c1-200) ($(( $(date +%s)-s )) s) $(python3 "$M/cells.py" "$GEN/matrix-$a" 2>&1 | head -1 | cut -c1-200)" >> "$o"
  rm -rf "$GEN/matrix-$a"
  echo "same file at the end: $([[ "$(shasum -a 256 < "$f" | cut -c1-16)" == "$h" ]] && echo yes || echo NO)" >> "$o"
  echo "$a: $(grep -c -E '^gate exit 0 hard findings: 0|^scan exit 0|silhouette: OK|validate: 0 issues|sweep: 0 findings|^distance: .*largest [0-9]+%$|^check: exit 0 ✓|^matrix exit 0 .* 0 fail|^same file at the end: yes' "$o") of 9 clean"
done
