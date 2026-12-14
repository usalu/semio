#!/bin/zsh
# render-job.sh <root> <out dir> "<asset> <scale> <pose> <viewpoint> <view>"…: realistic SVG sheets of assets of a catalog root, then PNG at 1800 px; run it as one grant: repo capacity run --memory=1500 --language=en -- zsh render-job.sh …
root="${1:A}"; out="${2:A}"; shift 2; mkdir -p "$out"; cd /Users/ueli/Documents/semio
cli="$PWD/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️cli/🟦️.ts"
png="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/png.ts"
for row in "$@"; do set -- ${=row}; d="$out/$1-$2-$3-$4-$5"
  repo tools exec bun -- "$cli" --catalog "$root" --asset "$1" --style realistic --pose "$3" --view "$5" --viewpoint "$4" --scale "$2" --fps 25 --format svg --language en --out "$d" > "$d.log" 2>&1 || echo "FAILED $row"
done
repo tools exec bun -- "$png" 1800 $(find "$out" -name "*.svg") > "$out/png.log" 2>&1; echo "png exit $?"
