#!/bin/zsh
# 🩺️ The check CLI of catalog files alone, one after the other inside the grant of its caller: checks.sh <id>… writes `$GEN/check/<id>.txt` headed by the digest of the file and prints the verdict line with every problem line.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/check"
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"; o="$GEN/check/$a.txt"
  echo "check of $(date +%F\ %H:%M), sha-256 $(shasum -a 256 < "$f" | cut -c1-16)" > "$o"
  (cd "$S" && timeout 3000 "$B" "🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$a") >> "$o" 2>&1; echo "exit $?" >> "$o"
  grep -E "^(✓|✗)|residual|suitability-|^exit" "$o" | cut -c1-220
done
