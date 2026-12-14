#!/bin/zsh
# 🛡️ The silhouette guard, `validateAsset` and the three-views sweep (`MR/measure.ts`) of catalog files as they are, one process per asset inside the grant of its caller: guard.sh <label> <id>… writes `$GEN/<label>/guard-<id>.txt` headed by the digest of the file.
source "${0:A:h}/env.sh"
d="$GEN/$1"; mkdir -p "$d"; shift
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"; h="$(shasum -a 256 < "$f" | cut -c1-16)"
  grep -qs "^sha-256 $h" "$d/guard-$a.txt" && grep -q "three-views sweep" "$d/guard-$a.txt" && continue
  { echo "sha-256 $h"; (cd "$S/📦️packages/🟦️typescript" && timeout 1200 "$B" "$M/measure.ts" "$a") } > "$d/guard-$a.txt" 2>&1
  echo "$a: $(grep -cE 'silhouette: OK|validate: 0 issues|sweep: 0 findings' "$d/guard-$a.txt") of 3"
done
