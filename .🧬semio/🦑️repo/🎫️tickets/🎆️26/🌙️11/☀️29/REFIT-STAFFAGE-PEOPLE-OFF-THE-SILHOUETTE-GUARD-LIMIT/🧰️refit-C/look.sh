#!/bin/zsh
# 🖼️ The three-view sheet of a person as PNG from the product preview: look.sh <tag> <id|file.json> [scales] writes `$GEN/look/<tag>/*.png` (rasterised by `svg-png.ts` of fixer SH-1) for the catalog asset or a trial copy.
source "${0:A:h}/env.sh"
o="$GEN/look/$1"; rm -rf "$o"; mkdir -p "$o"; SH="${M:h:h}/🧰️silhouette/SH-1"
src=(--asset "${${2:t}%.json}"); [[ "$2" == *.json ]] && src+=(--file "$2")
for sc in ${=3:-50}; do
  (cd "$S" && timeout 300 "$B" "🔨️modules/🎨️depiction/🖨️preview/🟦️.ts" $src --style realistic --scale $sc --view light-solid --views --projection third --flow none --no-png --out "$o" > /dev/null 2> "$o/err.txt") || { echo "fail $sc"; head -3 "$o/err.txt"; }
done
rm -f "$o/err.txt"; svgs=("$o"/*.svg(N)); (( $#svgs )) && "$B" "$SH/svg-png.ts" ${DPI:-110} $svgs; ls "$o"
