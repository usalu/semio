#!/bin/bash
# 🖼️ Renders one asset in its default pose as dark-line SVG and PNG for every viewpoint, language and authored scale.
# usage: render.sh <out dir> <slug> <pose> <scale>...
R="$(cd "$(dirname "$0")/../../../../../../../.." && pwd)"
CLI="$R/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️cli/🟦️.ts"
out="$1"; slug="$2"; pose="$3"; shift 3
for scale in "$@"; do for vp in elevation front plan; do for lang in en de; do
  d="$out/$slug-$scale-$vp-$lang"
  repo tools exec bun -- "$CLI" --asset "$slug" --style realistic --pose "$pose" --view dark-line --viewpoint "$vp" --scale "$scale" --fps 25 --format svg --language "$lang" --out "$d" || echo "FAILED $slug $scale $vp $lang"
done; done; done
