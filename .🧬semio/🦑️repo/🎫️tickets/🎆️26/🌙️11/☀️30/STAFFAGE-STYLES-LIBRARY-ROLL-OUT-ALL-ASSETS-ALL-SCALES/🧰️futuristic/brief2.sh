#!/bin/sh
# 🔎️ Worker c: the tight modelling brief of one asset (left and centre bones, 1:50 solids without face and fingers, bounds, scale bones): sh brief2.sh <category/slug>
cd "$(dirname "$0")" || exit 1
sh ./brief.sh "$1" 2>&1 | grep -v "brow\|eyelid\|iris\|pupil\|eye-\|nose\|lips\|mouth\|chin\|ear-\|lace\|-r|\|-r<\|^   [a-z0-9-]*-r \|proximal\|middle-\|distal\|metacarpal\|finger\|^scale 200\|^   [a-z0-9-]* [0-9]*: \|^pose\|   2D\|button\|^clips" | sed -E 's/ w 0.000 0.000 1.000$//; s/ valid .*//; s/rest world \[ahead up left\] //; s/^([0-9]+) rep bones \[(.*)\]/\1: \2/; s/'"'"'//g' | cut -c1-300
python3 - "$1" <<'PY'
import json,sys
a=json.load(open(f"/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/{sys.argv[1]}/🔣️.json"))["asset"]
print("poses",[p["id"] for p in a["poses"]],"clips",[(c["id"],c["durationS"]) for c in a["clips"]])
print("materials",[m["id"] for m in a["materials"]])
PY
