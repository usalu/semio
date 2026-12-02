#!/bin/sh
# 🗞️ Looks at one aquarell asset at the given scales and lays the looks on one sheet: sh 🧰️aquarell/sheet-b.sh <slug> "<scales>" [look arguments, e.g. --pose <id>]; writes 🗑️generated/aquarell/b-<slug>-sheet.png and prints the checks.
cd "$(dirname "$0")/.." || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
slug=$1; scales=$2; shift 2
out="$PWD/🗑️generated/aquarell"
html="$out/b-$slug-sheet.html"
echo '<html><body style="margin:0;background:#f7f3e8">' > "$html"
for scale in $scales; do
  png=$(repo capacity run --memory=1500 --cpu=1 -- "$BUN" "🧰️aquarell/👀️look-b.ts" --asset "$slug" --scale "$scale" "$@" 2>&1 | grep -v capacity | tee /dev/stderr | grep "\.png$")
  echo "<img src=\"file://$png\" style=\"display:block;height:${SHEET_ROW:-620}px\">" >> "$html"
done 2>&1
echo '</body></html>' >> "$html"
count=$(echo $scales | wc -w)
repo capacity run --memory=1500 --cpu=1 -- "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --hide-scrollbars --screenshot="$out/b-$slug-sheet.png" --window-size=${SHEET_WIDTH:-1500},$((count * ${SHEET_ROW:-620})) "file://$html" >/dev/null 2>&1
echo "$out/b-$slug-sheet.png"
