#!/bin/zsh
# ⛓️ The whole way of people inside one grant, one after the other: per id the digest of the catalog file of this moment, the trial copy by `refit.ts` (from the backup of the first write when there is one, so the ops always apply to the file the lane found), the gate over every subject on the copy (`MR/gate.ts`, no hard finding) and its light proof (`light.sh`) and, only when it passed, the write with the first part of the proof (`prove.sh <id> write`); the matrix and `🧊️model-catalog` are requests of their own (`drive.sh`). chain.sh <id>…
source "${0:A:h}/env.sh"
mkdir -p "$GEN/try"
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"
  shasum -a 256 < "$f" | cut -c1-16 > "$GEN/try/$a.base"
  src=(); [[ -f "$GEN/backup/$a.json" ]] && src=(--in "$GEN/backup/$a.json")
  zsh "$A/run.sh" refit.ts "$a" $src --out "$GEN/try/$a.json" 2>&1 | grep -E "REFUSED|written|unchanged|rror" > "$GEN/try/$a.tool.txt"
  grep -q "^written" "$GEN/try/$a.tool.txt" || { echo "$a: no trial copy"; continue; }
  (cd "$T" && timeout 1500 "$B" "$M/gate.ts" "$GEN/try/$a.json" --soft > "$GEN/try/$a.gate.txt" 2>&1)
  grep -q "^hard findings: 0" "$GEN/try/$a.gate.txt" || { echo "$a: the gate of the trial copy has $(tail -1 "$GEN/try/$a.gate.txt"), nothing written"; continue; }
  zsh "$A/light.sh" "$a" | grep -q "PASS" && zsh "$A/prove.sh" "$a" write
  echo "$a: $(tail -1 "$GEN/light/$a.txt") / $(head -1 "$GEN/proof/$a.txt" 2>/dev/null)"
done
