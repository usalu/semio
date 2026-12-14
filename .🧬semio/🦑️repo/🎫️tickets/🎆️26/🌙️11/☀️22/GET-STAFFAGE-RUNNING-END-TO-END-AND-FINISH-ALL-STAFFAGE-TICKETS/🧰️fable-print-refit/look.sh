#!/bin/zsh
# 🖼️ The side elevation, front elevation and plan of an asset file as enlarged PNGs from the product preview (light-solid, no flow), inside the grant of its caller: look.sh <asset json> <id> <out dir> <scale> <pose>… writes `<out dir>/<scale>-<pose>-<viewpoint>.png`, the drawing cut out of a card rendered 8000 pixels wide. `PROFILE=<print profile>` draws a file the default profile refuses.
source "${0:A:h}/env.sh"
file="$1"; a="$2"; o="$3"; sc="$4"; shift 4
mkdir -p "$o"
for pose in "$@"; do
  for vp in elevation front plan; do
    d="$o/.tmp-$sc-$pose-$vp"; rm -rf "$d"; mkdir -p "$d"
    (cd "$S" && "$B" "🔨️modules/🎨️depiction/🖨️preview/🟦️.ts" --asset "$a" --file "$file" --style realistic --scale "$sc" --pose "$pose" --view light-solid --viewpoint "$vp" --flow none --no-png --language en ${=PROFILE:+--profile $PROFILE} --out "$d" 2>&1 | grep -v "\.svg$")
    svgs=("$d"/*.svg(N)); (( $#svgs )) && "$B" "$P/svg-png.ts" "$svgs[1]" "$o/$sc-$pose-$vp.png" 8000
    rm -rf "$d"
  done
done
ls "$o"
