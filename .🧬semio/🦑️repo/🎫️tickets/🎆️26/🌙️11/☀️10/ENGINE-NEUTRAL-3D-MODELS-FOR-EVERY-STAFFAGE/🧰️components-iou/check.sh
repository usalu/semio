#!/bin/bash
# 🩺️ Catalog check CLI with the volume rules for each given asset: check.sh <slug>...
R="$(cd "$(dirname "$0")/../../../../../../../.." && pwd)"
for slug in "$@"; do
  repo tools exec bun -- "$R/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --asset "$slug" --volumes
  echo "check $slug exit $?"
done
