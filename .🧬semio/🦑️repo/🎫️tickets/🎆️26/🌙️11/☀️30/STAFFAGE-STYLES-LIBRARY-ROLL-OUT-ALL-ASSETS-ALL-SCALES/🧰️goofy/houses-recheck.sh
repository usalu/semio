#!/bin/sh
# 🔁 Re-checks single scales of goofy houses after a touch-up, in ONE capacity grant: `repo capacity run --memory=2000 --cpu=1 -- sh houses-recheck.sh <slug>:<scale,scale> …` judges all eight files against the style schema, looks at the named scales at rest (one house and one scale per process) and renews the review sheets of the named houses.
here="$(cd "$(dirname "$0")" && pwd)"
for slug in garden-veranda-house twin-cantilever-house street-court-house slope-cantilever-house courtyard-pool-house corner-football-house hillside-badminton-house stacked-box-house; do repo tools exec --light bun -- "$here/schema.ts" "🏠️houses/$slug"; done
for pair in "$@"; do sh "$here/houses-look.sh" "--scale ${pair#*:}" "${pair%%:*}"; done
for pair in "$@"; do python3 "$here/houses-sheet.py" "${pair%%:*}"; done
