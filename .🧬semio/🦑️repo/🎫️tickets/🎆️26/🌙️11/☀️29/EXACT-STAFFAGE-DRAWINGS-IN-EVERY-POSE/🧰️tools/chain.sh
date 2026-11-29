#!/bin/zsh
# ⛓️ The way of assets to the catalog inside one grant, one after the other: the digest of the catalog file of this moment, the trial copy (`reauthor.ts <id> --out`), the light proof of the copy (`light.sh`) and, only when it passed, the write with the first part of the proof (`prove.sh <id> write`); the matrix and `🧊️model-catalog` are requests of their own. chain.sh <id>…
source "${0:A:h}/env.sh"
mkdir -p "$GEN/try"
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"
  shasum -a 256 < "$f" | cut -c1-16 > "$GEN/try/$a.base"
  zsh "$X/run.sh" reauthor.ts "$a" --out "$GEN/try/$a.json" 2>&1 | grep -E "BODY|written|unchanged|rror" | cut -c1-600 | tee "$GEN/try/$a.tool.txt"
  [[ -s "$GEN/try/$a.json" ]] || continue
  zsh "$X/light.sh" "$a" | grep -q "PASS" && zsh "$X/prove.sh" "$a" write
done
