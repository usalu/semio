#!/bin/sh
# 🏠️ Lane fable-houses-manga: one capacity grant that refreshes the rig facts, authors one house sheet (draft, or with CATALOG=1 the catalog rendition) and checks and previews it with `house-look.ts`.
# Usage: [MEMORY=1300] [LIMIT=1250] [EVAL_SLUGS=a,b] [CATALOG=1] [CELLS="elevation front-left"] sh house-run.sh <slug>[+<slug>…] <scale>[,<scale>…] [house-look.ts options, e.g. --pose glazing-open --width 1400]; one bun process per scale and cell group, each under the watchdog of house-job.sh.
HERE="$(cd "$(dirname "$0")" && pwd)"
cd "$HERE/../../../../../../../.." || exit 1
repo capacity run --memory="${MEMORY:-1300}" --cpu=1 -- sh "$HERE/house-job.sh" "$@" 2>&1 | grep -v "^\[capacity\]\|^Run .* ended\|^Sealed\|^Last promotion\|^Live files\|^  [^ ]" | cut -c1-900
