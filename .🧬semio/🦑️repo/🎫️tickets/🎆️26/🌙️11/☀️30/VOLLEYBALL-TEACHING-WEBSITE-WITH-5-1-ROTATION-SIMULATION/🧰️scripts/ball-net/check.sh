#!/bin/sh
# 🩺️ Runs the catalog check of one asset file: `sh check.sh <asset-id> [extra args]`.
cd /Users/ueli/Documents/semio && id="$1" && shift && repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🩺️check/🟦️.ts" --file "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/$id/🔣️.json" "$@" 2>&1 | grep -v "^\[capacity\]\|^\[repo\]\|^\[tools\]"
