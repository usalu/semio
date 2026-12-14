#!/bin/zsh
# 🎯️ `exact.ts` for catalog files, one process per asset inside the grant of its caller: exacts.sh <id>… writes `$GEN/exact/<id>.txt` headed by the digest of the file and prints the last line of each.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/exact"
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"; h="$(shasum -a 256 < "$f" | cut -c1-16)"
  grep -qs "^sha-256 $h" "$GEN/exact/$a.txt" && grep -q "largest share" "$GEN/exact/$a.txt" || { echo "sha-256 $h"; timeout 1200 zsh "$A/run.sh" "$D/exact.ts" "$a" 2>&1 } > "$GEN/exact/$a.txt"
  tail -1 "$GEN/exact/$a.txt" | cut -c1-200
done
