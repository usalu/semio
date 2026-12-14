#!/usr/bin/env bash
# Usage: render.sh <stage root> <asset id> <pose,pose,...> <scale>...   the export CLI drawing (dark-line, realistic) of the staged asset in each pose in the three views in en and de as SVG and PNG, one capacity request (MEMORY in MB, default 1200); output 🗑️generated/fable-plants-components/render/<id>-<pose>-<scale>-<view>-<language>/
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; T="$(cd "$HERE/.." && pwd)"; ROOT="$(cd "$T/../../../../../../.." && pwd)"
S="$ROOT/🎓️teaching/🏛️architecture/🧍️staffage"; BUN="$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)"; O="$T/🗑️generated/fable-plants-components/render"; mkdir -p "$O"
IOU="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="${MEMORY:-1200}" --language=en -- "$0" "$@"; fi
stage="$1"; id="$2"; poses="$3"; shift 3
for pose in ${poses//,/ }; do for scale in "$@"; do for view in elevation front plan; do for language in en de; do d="$O/$id-$pose-$scale-$view-$language"
  "$BUN" "$S/🔨️modules/📤️export/🎬️cli/🟦️.ts" --catalog "$stage" --asset "$id" --style realistic --pose "$pose" --view dark-line --viewpoint "$view" --scale "$scale" --fps 25 --format svg --language "$language" --out "$d" > "$d.log" 2>&1 || echo "FAILED $d"
  for svg in "$d"/*.svg; do "$BUN" "$IOU/png.ts" 1400 "$svg" > /dev/null 2>&1; done
done; done; done; done; ls "$O" | wc -l
