#!/bin/zsh
# 🛡️ The silhouette guard, `validateAsset` and the three-views sweep of assets (`MR/measure.ts`), one process per asset inside the grant of its caller, resumable: guard.sh <label> <id>… writes `$GEN/<label>/guard-<id>.txt`.
source "${0:A:h}/env.sh"
d="$GEN/$1"; mkdir -p "$d"; shift
for a in "$@"; do
  [[ -s "$d/guard-$a.txt" ]] && grep -q "three-views sweep" "$d/guard-$a.txt" && continue
  (cd "$S/📦️packages/🟦️typescript" && timeout 1200 "$B" "$M/measure.ts" "$a") > "$d/guard-$a.txt" 2>&1
done
