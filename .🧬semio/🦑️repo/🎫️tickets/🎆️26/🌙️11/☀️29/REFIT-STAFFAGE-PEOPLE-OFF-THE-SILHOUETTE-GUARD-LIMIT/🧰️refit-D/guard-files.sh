#!/bin/zsh
# 🛡️ The silhouette guard, `validateAsset` and the three-views sweep (`MR/measure.ts`) of document files outside the catalog (the pre-ticket files of `$GEN/before`), one process per file inside the grant of its caller: guard-files.sh <label> <file.json>… writes `$GEN/<label>/guard-<name>.txt`.
source "${0:A:h}/env.sh"
d="$GEN/$1"; mkdir -p "$d"; shift
for f in "$@"; do
  n="${${f:t}%.json}"; [[ -s "$d/guard-$n.txt" ]] && grep -q "three-views sweep" "$d/guard-$n.txt" && continue
  (cd "$S/📦️packages/🟦️typescript" && timeout 1200 "$B" "$M/measure.ts" "$f") > "$d/guard-$n.txt" 2>&1
done
