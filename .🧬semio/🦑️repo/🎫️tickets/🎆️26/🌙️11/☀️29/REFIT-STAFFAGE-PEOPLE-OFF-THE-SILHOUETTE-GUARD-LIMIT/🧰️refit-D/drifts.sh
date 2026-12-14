#!/bin/zsh
# 🧲️ `drift.ts` for catalog files or trial copies, one after the other inside the grant of its caller: drifts.sh <id | file.json>… writes `$GEN/drift/<id>.txt` and prints its last line.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/drift"
for a in "$@"; do
  n="${${a:t}%.json}"
  (cd "$T" && timeout 1500 "$B" "$D/drift.ts" "$a" > "$GEN/drift/$n.txt" 2>&1)
  echo "$n: $(tail -1 "$GEN/drift/$n.txt" | cut -c1-200)"
done
