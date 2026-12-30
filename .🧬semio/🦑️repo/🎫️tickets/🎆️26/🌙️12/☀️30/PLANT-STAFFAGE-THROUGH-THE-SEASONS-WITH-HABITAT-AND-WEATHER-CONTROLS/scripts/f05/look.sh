#!/bin/bash
# 👁️ look.sh <asset> <scale> <name> <stages> [view] [snow]: writes 🗑️generated/f05/<name>.png from look.ts (the catalog season file) via Quick Look; SIZE and CROP=x,y,size as in look.ts. For shaping only, proof.sh is the proof.
T="$(cd "$(dirname "$0")/../.." && pwd)"; G="$T/🗑️generated/f05"; mkdir -p "$G"
S="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/$1/🍂️season/🔣️.json"
node "$T/scripts/f05/look.ts" "$1" "${SEASON:-$S}" "$2" "$G/$3.svg" "$4" "${5:-elevation}" "$6" >/dev/null && qlmanage -t -s "${SIZE:-2000}" -o "$G" "$G/$3.svg" >/dev/null 2>&1 && mv "$G/$3.svg.png" "$G/$3.png" && rm "$G/$3.svg" && echo "$G/$3.png"
