#!/bin/zsh
# 🖋️ The outlines of a person inside the grant of its caller: outline.sh <id> reads the `outlines` of `people/<id>.json` (scale → view → specs of `R2-HB/outline.ts`: `<shape id>=<solid id>[+<solid id>…][@key=value,…]`) and writes `people/<id>.ops.json` anew from the catalog file of this moment; without outlines it removes the file.
source "${0:A:h}/env.sh"
a="$1"; o="$FB/people/$a.ops.json"
rm -f "$o"
python3 -c '
import json, sys
for scale, views in json.load(open(sys.argv[1])).get("outlines", {}).items():
    for view, specs in views.items():
        if specs: print(scale, view, " ".join(specs))
' "$FB/people/$a.json" | while read -r scale view specs; do
  zsh "$FB/run.sh" "$U/🧰️silhouette/R2-HB/outline.ts" "$a" "$scale" "$view" "$o" ${=specs} 2>&1 | sed "s/^/$scale $view /" | cut -c1-260
done
