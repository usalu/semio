#!/bin/sh
# 📏️ Prints the compact ruler of one asset (bones without fingers, the realistic 1:200 parts with their rest boxes, the 2D boxes of the default pose): sh 🧰️aquarell/ruler-b.sh <slug>; needs `<bun> 🧰️aquarell/📏️ruler.ts <slug> 200 > 🗑️generated/aquarell/b-ruler-<slug>.txt`.
f="$(dirname "$0")/../🗑️generated/aquarell/b-ruler-$1.txt"
grep "^==" "$f" | cut -c1-200
awk '/^-- bones/{b=1;next} /^-- 1:/{b=0} b' "$f" | grep -v -E "^(thumb|index|middle|ring|little|finger)" | sed -E 's/ +o \[/ o[/; s/\] len / L/; s/, /,/g; s/0\.00/0/g; s/1\.00/1/g' | cut -c1-120
awk '/^-- 1:/{p=1} p' "$f" | sed -E 's/ +/ /g; s/ (body|detail|texture|glazing) / /' | cut -c1-150
