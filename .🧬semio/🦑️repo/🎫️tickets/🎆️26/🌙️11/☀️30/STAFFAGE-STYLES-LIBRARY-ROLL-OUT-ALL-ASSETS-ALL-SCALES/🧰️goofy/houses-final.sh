#!/bin/sh
# 🏠 The whole check of goofy houses in ONE capacity grant, one house and one scale per process: `repo capacity run --memory=2000 --cpu=1 -- sh houses-final.sh <slug>…` renews frames and rendition of each house, judges each file against the style schema, looks at its four scales at rest and makes the review sheets, at 1:100 in the pose `glazing-open` and at 1:200 in one clip (`swing` at 0.8 s where the house has a swing, else `doors-open` at 2 s).
here="$(cd "$(dirname "$0")" && pwd)"
for slug in "$@"; do
  repo tools exec --light bun -- "$here/frames.ts" "🏠️houses/$slug" > /dev/null
  (cd "$here" && python3 "$slug.py" | grep -v bounds | grep -v "low parts")
done
for slug in "$@"; do repo tools exec --light bun -- "$here/schema.ts" "🏠️houses/$slug"; done
sh "$here/houses-look.sh" "" "$@"
python3 "$here/houses-sheet.py" "$@"
sh "$here/houses-look.sh" "--scale 100 --pose glazing-open" "$@"
for slug in "$@"; do
  case "$slug" in
    corner-football-house|slope-cantilever-house|twin-cantilever-house) sh "$here/houses-look.sh" "--scale 200 --clip swing --t 0.8" "$slug";;
    *) sh "$here/houses-look.sh" "--scale 200 --clip doors-open --t 2" "$slug";;
  esac
done
