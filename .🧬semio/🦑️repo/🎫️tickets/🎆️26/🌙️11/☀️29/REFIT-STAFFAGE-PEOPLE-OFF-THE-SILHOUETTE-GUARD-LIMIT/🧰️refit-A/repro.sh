#!/bin/zsh
# 🔁️ Whether the catalog file of each person is its ops applied to the file the lane found: repro.sh <id>… refits the backup with `ops/<id>.json` and compares the digest with the catalog file; prints the digests before and after and the byte sizes.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/repro"
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"
  [[ -f "$GEN/backup/$a.json" ]] || { echo "$a: not written"; continue; }
  zsh "$A/run.sh" refit.ts "$a" --in "$GEN/backup/$a.json" --out "$GEN/repro/$a.json" > /dev/null 2>&1
  x="$(shasum -a 256 < "$GEN/repro/$a.json" | cut -c1-16)"; y="$(shasum -a 256 < "$f" | cut -c1-16)"
  echo "$a: $(shasum -a 256 < "$GEN/backup/$a.json" | cut -c1-16) ($(wc -c < "$GEN/backup/$a.json" | tr -d ' ') bytes) -> $y ($(wc -c < "$f" | tr -d ' ') bytes) $([[ $x == $y ]] && echo same || echo "DIFFERS from the ops ($x)")"
done
