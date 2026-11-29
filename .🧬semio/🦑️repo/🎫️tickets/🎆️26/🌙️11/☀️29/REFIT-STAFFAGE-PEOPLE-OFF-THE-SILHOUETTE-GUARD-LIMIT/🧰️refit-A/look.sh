#!/bin/zsh
# 🖼️ The three-view sheet of a person as PNG from the product preview, before (catalog file) and after (trial copy): look.sh <id> [scales] writes `$GEN/look/<id>/{before,after}/*.png` (rasterised by `svg-png.ts` of fixer SH-1).
source "${0:A:h}/env.sh"
a="$1"; SH="${M:h:h}/🧰️silhouette/SH-1"
for tag in before after; do
  o="$GEN/look/$a/$tag"; rm -rf "$o"; mkdir -p "$o"
  src=(--asset $a); [[ $tag == after ]] && src+=(--file "$GEN/try/$a.json"); [[ $tag == before && -f "$GEN/backup/$a.json" ]] && src+=(--file "$GEN/backup/$a.json")
  for sc in ${=2:-50 100}; do
    (cd "$S" && timeout 300 "$B" "🔨️modules/🎨️depiction/🖨️preview/🟦️.ts" $src --scale $sc --view light-solid --views --projection third --flow none --no-png --out "$o" > /dev/null 2> "$o/err.txt") || { echo "fail $a $sc $tag"; head -3 "$o/err.txt"; }
  done
  rm -f "$o/err.txt"
  svgs=("$o"/*.svg(N)); (( $#svgs )) && "$B" "$SH/svg-png.ts" ${DPI:-110} $svgs
  ls "$o"
done
