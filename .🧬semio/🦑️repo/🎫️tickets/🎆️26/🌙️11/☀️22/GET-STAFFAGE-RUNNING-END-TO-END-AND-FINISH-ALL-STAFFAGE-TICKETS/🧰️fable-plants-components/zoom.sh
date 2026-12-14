#!/usr/bin/env bash
# Usage: zoom.sh <label> <slug> "<scale> <pose> <view> [x0,y0,x1,y1]"...   worst.ts with a cropped overlay (SVG and PNG) per view in one capacity request (MEMORY in MB, default 1000; FILE=<asset document json> measures a candidate file); output 🗑️generated/fable-plants-components/components/<label>-<slug>-<scale>-<pose>-<view>.zoom.{svg,png}
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; T="$(cd "$HERE/.." && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"
IOU="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou"; BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1000}" --language=en -- "$0" "$@"; fi
G="$T/🗑️generated/fable-plants-components/components"; mkdir -p "$G"; label="$1"; slug="$2"; shift 2
for a in "$@"; do set -- $a; f="$G/$label-$slug-$1-$2-$3.zoom"
  "$BUN" "$HERE/worst.ts" "$slug" "$1" "$2" "$3" --top "${TOP:-10}" ${FILE:+--file "$FILE"} --svg "$f.svg" ${4:+--window "$4"} 2>&1 | tail -14
  "$BUN" "$IOU/png.ts" 1400 "$f.svg" > /dev/null 2>&1
done
