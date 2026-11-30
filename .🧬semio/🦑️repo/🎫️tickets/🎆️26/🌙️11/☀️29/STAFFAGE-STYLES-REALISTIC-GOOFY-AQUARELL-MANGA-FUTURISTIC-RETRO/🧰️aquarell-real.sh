#!/bin/sh
# 🎞️ Real-pipeline aquarell sheet as PNG: sh 🧰️aquarell-real.sh <slug> [pose|-] [light-solid|dark-solid|light-line|dark-line] [elevation|front|plan]
cd "$(dirname "$0")" || exit 1
mkdir -p "🗑️generated/aquarell"
tag="$1"; [ "${2:--}" = "-" ] || tag="$tag-$2"; tag="$tag-${3:-light-solid}"; [ -z "$4" ] || tag="$tag-$4"
repo "./🧰️aquarell-render.ts" "$1" "${2:--}" "${3:-light-solid}" "🗑️generated/aquarell/$tag.svg" $4 && sh "🧰️aquarell-png.sh" "🗑️generated/aquarell/$tag.svg" 1800
