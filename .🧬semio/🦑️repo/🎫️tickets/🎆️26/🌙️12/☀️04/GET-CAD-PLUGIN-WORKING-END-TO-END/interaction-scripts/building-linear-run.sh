#!/bin/sh
# Runs every building-linear event script through the ticket simulator; pass a script name to see one trace.
cd "$(dirname "$0")" || exit 1
A="$(cd ../../../../../../../.. && pwd)/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions"
for name in ${1:-wall-full wall-cancel door-full door-cancel window-full railing-full railing-cancel beam-full beam-cancel}; do
  case "$name" in
    wall-*) spec="🛡️placeWall.json"; scene="" ;;
    door-*) spec="🚪️placeDoor.json"; scene="building-linear-scene-wall.json" ;;
    window-*) spec="🪟️placeWindow.json"; scene="building-linear-scene-wall.json" ;;
    railing-*) spec="🚧️placeRailing.json"; scene="" ;;
    beam-*) spec="🪵️placeBeam.json"; scene="building-linear-scene-columns.json" ;;
  esac
  echo "=== $name"
  if [ -n "$1" ]; then python3 -I ../simulate-interaction.py "$A/$spec" ${scene:+--scene "$scene"} --script "building-linear-$name.json"
  else python3 -I ../simulate-interaction.py "$A/$spec" ${scene:+--scene "$scene"} --script "building-linear-$name.json" | grep -E "^step|state .*->|COMMIT|REFUSED|preview of|final state"; fi
done
