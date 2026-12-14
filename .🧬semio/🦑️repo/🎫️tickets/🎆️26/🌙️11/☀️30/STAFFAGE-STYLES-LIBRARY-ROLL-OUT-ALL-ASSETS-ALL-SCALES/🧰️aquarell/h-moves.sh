#!/bin/sh
# 🚪 One heavy job for the moving parts of house sheets: per house the pose `glazing-open` and the clip `doors-open` at 1 s (and `swing` at 0.5 s where the house has one) through look3d.ts at one scale (default 200), one bun process each, peak memory printed; the contact sheet of the clip is kept as <slug>-<scale>-moved-contact.png and the one of the rest pose is put back. Run under one grant: repo capacity run --memory=800 --cpu=1 -- sh h-moves.sh <scale> <slug> …
cd "$(dirname "$0")" || exit 1
BUN=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
scale=$1; shift
G=../🗑️generated/aquarell
"$BUN" h-schema.ts "$@" 2>&1
for slug in "$@"; do
  T=$(mktemp)
  [ -f "$G/3d/$slug-$scale-contact.png" ] && cp "$G/3d/$slug-$scale-contact.png" "$G/3d/$slug-$scale-rest.png"
  run() { /usr/bin/time -l -o "$T" "$BUN" look3d.ts --asset "$slug" --scale "$scale" --px-per-mm 1.25 --terrain "$(cat "$G/terrain/$slug.txt" 2>/dev/null)" "$@" 2>&1 | grep -E "issue|like with like|validators|rest:|pose:|rror" | sed -E "s/^/  $slug $scale $2 /; s/\(real [^)]*\)//g"; awk '/maximum resident set size/ { printf "   peak %d MB\n", $1 / 1048576 }' "$T"; }
  run --pose glazing-open
  "$BUN" look.ts "$slug" --scales "$scale" --pose glazing-open --width 1700 2>&1 | sed -E "s|.*/||"
  if grep -q '"id": *"swing"' "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🏠️houses/$slug/🔣️.json"; then run --clip swing --t 0.5; fi
  run --clip doors-open --t 1
  mv "$G/3d/$slug-$scale-contact.png" "$G/3d/$slug-$scale-moved-contact.png"
  [ -f "$G/3d/$slug-$scale-rest.png" ] && mv "$G/3d/$slug-$scale-rest.png" "$G/3d/$slug-$scale-contact.png"
  rm -f "$T"
done
