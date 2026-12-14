#!/usr/bin/env bash
# Usage: diag.sh <label> <slug> "<scale> <pose> <view>"...   overlay of volume (blue) and drawing (red) of each named view with the tools of the ENGINE-NEUTRAL ticket, plus the evaluated shapes and solid extents; one capacity request (MEMORY in MB, default 1000); output 🗑️generated/fable-plants-components/components/<label>-<slug>-<scale>-<pose>-<view>.{svg,png,shapes.txt}
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; T="$(cd "$HERE/.." && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"
IOU="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou"; BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1000}" --language=en -- "$0" "$@"; fi
G="$T/🗑️generated/fable-plants-components/components"; mkdir -p "$G"; label="$1"; slug="$2"; shift 2
for a in "$@"; do set -- $a; f="$G/$label-$slug-$1-$2-$3"
  "$BUN" "$IOU/diag.ts" "$slug" "$1" "$2" "$3" "$f.svg" 2>&1 | grep -E "iou|rror"
  "$BUN" "$IOU/png.ts" 1600 "$f.svg" > /dev/null 2>&1
  "$BUN" "$IOU/shapes.ts" "$slug" "$1" "$2" "$3" > "$f.shapes.txt" 2>&1
done
