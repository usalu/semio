#!/bin/zsh
# 📊️ The matrix of the multiview suite of single people to its end, one after the other inside the grant of its caller: matrix.sh <id>… writes `$GEN/matrix-<id>/`, the log `$GEN/final/<id>-matrix.log` and one line per person into `$GEN/final/matrix.txt` (cells by status, `cells.py` of the fixer).
source "${0:A:h}/env.sh"
mkdir -p "$GEN/final"; cd "$T"
for a in "$@"; do
  rm -rf "$GEN/matrix-$a"; s=$(date +%s); timeout ${MATRIX_TIMEOUT:-5400} "$B" 📊️matrix.ts --language en --out "$GEN/matrix-$a" --jobs 1 --fresh --assets "$a" > "$GEN/final/$a-matrix.log" 2>&1
  echo "$a: matrix exit $? $(grep '\[matrix\].*cells:' "$GEN/final/$a-matrix.log" | tail -1 | cut -c1-200) ($(( $(date +%s)-s )) s) $(python3 "$M/cells.py" "$GEN/matrix-$a" 2>&1 | head -1 | cut -c1-200), sha-256 $(shasum -a 256 < "$(ls "$C"/*/"$a"/🔣️.json)" | cut -c1-16)" | tee -a "$GEN/final/matrix.txt"
done
