#!/usr/bin/env sh
# Exports the catalogue staffage of the LLM cover axonometry as isometric light-line SVG (asset, pose, camera azimuth from ahead towards the asset's right, scale denominator) into the ticket's generated folder.
# The exports run in parallel because every `repo tools exec` call takes minutes on a busy machine.
# Usage (from the repo root): sh <ticket>/cover-staffage-export.sh
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"
out="$ticket/🗑️generated/staffage"
cli="🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🎬️cli/🟦️.ts"
mkdir -p "$out"
while read -r asset pose azimuth scale; do
  [ -n "$asset" ] || continue
  mkdir -p "$out/$asset"
  repo tools exec bun -- "$cli" --asset "$asset" --pose "$pose" --style realistic --view light-line --viewpoint axonometric --camera "$azimuth,35.2644" --scale "$scale" --format svg --lang en --out "$out/$asset" 2>&1 | tail -1 &
done <<LIST
${COVER_STAFFAGE:-person-drinking-coffee sipping 20 100
person-in-winter-coat contact-left 45 100
schoolchild-with-backpack walking-midstance 45 100
labrador-dog trot-phase-2 45 100
multi-stem-birch ice 45 200
norway-spruce snow 45 200
scots-pine snow 45 200
city-bicycle parked-on-stand -45 100
roe-deer alert -20 100}
LIST
wait
