#!/bin/sh
# 🖼️ PNG drawings of one plant before and after, under one capacity grant: a catalog root of links is staged for before/<slug>.json and for landing/<slug>.json, and each row <scale>:<pose>:<viewpoint> is exported (realistic, dark-line, SVG, then PNG 1400 px) to 🗑️generated/fable-plant-poses/look/<before|after>-<slug>-<scale>-<pose>-<viewpoint>: look.sh <bun> <MB> <slug> <row>...
bun="$1"; mb="$2"; slug="$3"
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/../🗑️generated/fable-plant-poses"; R="/Users/ueli/Documents/semio"; S="$R/🎓️teaching/🏛️architecture/🧍️staffage"; C="$S/🗂️catalog"
if [ "${INSIDE:-}" != 1 ]; then INSIDE=1 exec repo capacity run --memory="$mb" --language=en -- "$0" "$@"; fi
shift 3; mkdir -p "$G/look"
for state in before after; do
  root="$G/stage-$state-$slug"; rm -rf "$root"; mkdir -p "$root/🌳️vegetation/$slug"
  for e in "$C"/*; do [ "$(basename "$e")" = "🌳️vegetation" ] || ln -s "$e" "$root/$(basename "$e")"; done
  for e in "$C/🌳️vegetation"/*; do [ "$(basename "$e")" = "$slug" ] || ln -s "$e" "$root/🌳️vegetation/$(basename "$e")"; done
  [ $state = before ] && cp "$D/before/$slug.json" "$root/🌳️vegetation/$slug/🔣️.json" || cp "$D/landing/$slug.json" "$root/🌳️vegetation/$slug/🔣️.json"
  ln -s "$C/🌳️vegetation/$slug/🎭️styles" "$root/🌳️vegetation/$slug/🎭️styles"
  for row in "$@"; do scale="${row%%:*}"; rest="${row#*:}"; pose="${rest%%:*}"; viewpoint="${rest#*:}"; d="$G/look/$state-$slug-$scale-$pose-$viewpoint"; rm -rf "$d"
    "$bun" "$S/🔨️modules/📤️export/🎬️cli/🟦️.ts" --catalog "$root" --asset "$slug" --style realistic --pose "$pose" --view dark-line --viewpoint "$viewpoint" --scale "$scale" --fps 25 --format svg --language en --out "$d" > "$d.log" 2>&1 || echo "FAILED $state $row"
  done
  rm -rf "$root"
done
"$bun" "$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/ENGINE-NEUTRAL-3D-MODELS-FOR-EVERY-STAFFAGE/🧰️components-iou/png.ts" 1400 $(find "$G/look" -name "*.svg" -path "*-$slug-*") > "$G/look/png-$slug.log" 2>&1; echo "png exit $?"
