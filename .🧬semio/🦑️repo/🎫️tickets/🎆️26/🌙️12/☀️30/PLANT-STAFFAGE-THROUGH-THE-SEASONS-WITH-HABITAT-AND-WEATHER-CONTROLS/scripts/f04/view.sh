#!/bin/bash
# 👁️ view.sh <asset> <stage> [progress] [views] [scale] [side px]: the fast stage sketch of the catalog season file → 🗑️generated/f04/<asset>-<stage>-<progress>.png
T="$(cd "$(dirname "$0")/../.." && pwd)"; G="$T/🗑️generated/f04"; mkdir -p "$G"
S="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation/$1/🍂️season/🔣️.json"
n="$G/$1-$2-${3:-0.5}"
node "$T/scripts/f04/view.ts" "$1" "$S" "${5:-50}" "$n.svg" "$2" "${3:-0.5}" "${4:-elevation}" >/dev/null && node "$T/scripts/m04/raster.ts" "$n.svg" "$n.png" "${6:-1800}" && rm "$n.svg" && echo "$n.png"
