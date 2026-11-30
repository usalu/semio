#!/bin/sh
# 🔍 One view of an already built aquarell sheet, large: sh 🧰️aquarell-zoom.sh <name[-pose]> <elevation|front|plan> [light|dark]
cd "$(dirname "$0")" || exit 1
S="../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
python3 "🧰️aquarell-preview.py" "🗑️generated/aq-$1.json" "🗑️generated/aq-$1-$2.svg" "${3:-light}" "$S/🎭️styles/aquarell/🔣️.json" "--$2" >/dev/null
sh "🧰️aquarell-png.sh" "🗑️generated/aq-$1-$2.svg" 1600
