#!/bin/zsh
# 🔦️ The scan of catalog folders inside the grant of its caller, one asset after the other, each in its own process: scan.sh <name> <category folder>… writes `$GEN/scan/<name>.txt` with the lines of `scan.ts` on the grids 17, 33 and `fine` for every asset of the folders that is not one of the 34 people of `people.txt` (those were scanned by lane D).
source "${0:A:h}/env.sh"
mkdir -p "$GEN/scan"; n="$1"; shift; o="$GEN/scan/$n.txt"; : > "$o"
for cat in "$@"; do for f in "$C/$cat"/*/🔣️.json; do
  a="${${f:h}:t}"; grep -qx "$a" "$D/people.txt" && continue
  timeout 1200 zsh "$A/run.sh" "$G/scan.ts" "$f" 17 33 fine 2>&1 | cut -c1-600 >> "$o" || echo "$a FAILED exit $?" >> "$o"
done; done
echo "$n: $(grep -c ' seconds ' "$o") assets, $(grep -cE ' (17|33|fine) [1-9][0-9]*/' "$o") clip grids with excess, $(grep -c 'FAILED\|ERROR' "$o") errors"
