#!/bin/zsh
# ⛓️ The whole way of one asset inside one grant: the digest of the catalog file of this moment, the trial copy by the asset's tool (`<tool>.ts --out` of this folder, or `close.ts <id> --out` for `close`), the light proof of the copy (`light.sh`) and, only when it passed, the write with the first part of the proof (`prove.sh <id> write`); the matrix and `🧊️model-catalog` are requests of their own. chain.sh <id> <tool>
source "${0:A:h}/env.sh"
a="$1"; f="$(ls "$C"/*/"$a"/🔣️.json)"; mkdir -p "$GEN/try"
shasum -a 256 < "$f" | cut -c1-16 > "$GEN/try/$a.base"
if [[ "$2" == close ]]; then zsh "$F/run.sh" close.ts "$a" --out "$GEN/try/$a.json"; else zsh "$F/run.sh" "$2.ts" --out "$GEN/try/$a.json"; fi 2>&1 | grep -E "CLOSE|written|unchanged|rror" | tee "$GEN/try/$a.tool.txt"
[[ -s "$GEN/try/$a.json" ]] || exit 1
zsh "$F/light.sh" "$a" | grep -q "PASS" && zsh "$F/prove.sh" "$a" write
