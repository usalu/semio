#!/bin/zsh
# 🪞️ Whether the ops of this folder are on disk, inside the grant of its caller: applied.sh <id>… applies `ops/<id>.json` once more to the catalog file into `$GEN/applied/<id>.json` (`refit.ts`, never a write of the catalog) and prints `unchanged` when the result is the catalog file byte for byte, else how many lines differ.
source "${0:A:h}/env.sh"
mkdir -p "$GEN/applied"
for a in "$@"; do
  f="$(ls "$C"/*/"$a"/🔣️.json)"; t="$GEN/applied/$a.json"; rm -f "$t"
  r="$(zsh "$A/run.sh" "$D/refit.ts" "$a" --ops "$D/ops/$a.json" --out "$t" 2>&1 | grep -E "REFUSED|rror|^unchanged|^written" | cut -c1-200 | tr '\n' ' ')"
  if [[ -s "$t" ]]; then echo "$a $(shasum -a 256 < "$f" | cut -c1-16): $r$(cmp -s "$f" "$t" && echo "same bytes" || echo "$(diff "$f" "$t" | grep -c '^[<>]') lines differ")"; else echo "$a $(shasum -a 256 < "$f" | cut -c1-16): $r"; fi
  rm -f "$t"
done
