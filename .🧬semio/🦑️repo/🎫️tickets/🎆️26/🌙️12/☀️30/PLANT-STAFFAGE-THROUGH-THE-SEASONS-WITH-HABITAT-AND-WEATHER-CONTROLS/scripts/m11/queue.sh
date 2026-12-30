#!/bin/bash
# 📬️ Hands one sheet of a frozen draft to the render server and returns at once: queue.sh <asset> <name> <scale> <viewpoint> [preview args…]; the sheet lands in 🗑️generated/m11/<asset>/<name>/ with its log.
T="$(cd "$(dirname "$0")/../.." && pwd)"; G="$T/🗑️generated/m11"
asset="$1"; name="$2"; scale="$3"; viewpoint="$4"; shift 4
out="$G/$asset/$name"; rm -rf "$out"; mkdir -p "$out"; cd /Users/ueli/Documents/semio
nohup "$T/render.sh" preview --asset "$asset" --season "$G/$asset.frozen.json" --scale "$scale" --viewpoint "$viewpoint" --out "$out" "$@" > "$out/log.txt" 2>&1 &
