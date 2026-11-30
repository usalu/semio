#!/bin/sh
# 🚿 Aquarell round trip: author → evaluated rings (real evaluator) → preview SVG → PNG. sh 🧰️aquarell-build.sh <category/slug> [pose] [light|dark] [--view flags…]
cd "$(dirname "$0")" || exit 1
asset="$1"; name=$(basename "$asset"); pose="${2:--}"; theme="${3:-light}"; shift; shift 2>/dev/null; shift 2>/dev/null
S="../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
[ -f "🗑️generated/aq-frames.json" ] || repo "./🧰️aquarell-frames.ts" "🗑️generated/aq-frames.json" || exit 1
python3 "🧰️aquarell-author.py" style "$name" || exit 1
tag="$name"; [ "$pose" = "-" ] || tag="$name-$pose"; [ "$theme" = "light" ] || tag="$tag-$theme"
repo "./🧰️aquarell-rings.ts" "$asset" "$pose" "$S/$asset/🎭️styles/aquarell/🔣️.json" "🗑️generated/aq-$tag.json" || exit 1
python3 "🧰️aquarell-preview.py" "🗑️generated/aq-$tag.json" "🗑️generated/aq-$tag.svg" "$theme" "$S/🎭️styles/aquarell/🔣️.json" "$@"
sh "🧰️aquarell-png.sh" "🗑️generated/aq-$tag.svg" 1800
