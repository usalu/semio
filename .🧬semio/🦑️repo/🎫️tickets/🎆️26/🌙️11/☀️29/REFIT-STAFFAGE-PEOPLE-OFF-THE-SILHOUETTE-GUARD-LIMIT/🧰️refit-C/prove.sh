#!/bin/zsh
# 🩺️ The closing proof of catalog files as they are, one person after the other inside the grant of its caller: prove.sh <id>… writes per person `$GEN/final/<id>.txt` with one line per check: the gate over every subject (`MR/gate.ts --soft`), guard, `validateAsset` and three-views sweep (`MR/measure.ts`), the check CLI and the digest of the file; the logs lie beside it.
source "${0:A:h}/env.sh"
d="$GEN/final"; mkdir -p "$d"
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"; o="$d/$a.txt"
  echo "proof of $(date +%F\ %H:%M), sha-256 $(shasum -a 256 < "$f" | cut -c1-16), $(wc -c < "$f" | tr -d ' ') bytes" > "$o"
  (cd "$T" && timeout 3000 "$B" "$M/gate.ts" "$a" --soft > "$d/$a-gate.log" 2>&1); echo "gate exit $? $(tail -1 "$d/$a-gate.log" | cut -c1-200)" >> "$o"
  (cd "$S/📦️packages/🟦️typescript" && timeout 3000 "$B" "$M/measure.ts" "$a") > "$d/$a-measure.log" 2>&1; echo "measure exit $?" >> "$o"; grep -E "silhouette:|validate:|sweep:|bbox" "$d/$a-measure.log" | cut -c1-300 >> "$o"
  (cd "$S" && timeout 3000 "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a") > "$d/$a-check.log" 2>&1; echo "check: exit $? $(grep -m1 -E '^(✓|✗)' "$d/$a-check.log" | cut -c1-160)" >> "$o"
  echo "same file at the end: $([[ "$(shasum -a 256 < "$f" | cut -c1-16)" == "$(sed -n 's/.*sha-256 \([0-9a-f]*\),.*/\1/p' "$o" | head -1)" ]] && echo yes || echo NO)" >> "$o"
  echo "$a: $(grep -c -E 'gate exit 0 hard findings: 0|silhouette: OK|validate: 0 issues|sweep: 0 findings|check: exit 0|same file at the end: yes' "$o") of 6 clean"
done
