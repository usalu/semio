#!/bin/sh
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../../../../../.." && pwd)
assets="$root/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions"
run() {
  for script in "$here"/energy-structure-"$1"-*.json; do
    name=$(basename "$script" .json)
    out=$(python3 -I "$here/../simulate-interaction.py" "$assets/$2" --scene "$here/energy-structure-scene.json" --script "$script")
    printf '%s exit=%s ignored=%s | %s\n' "${name#energy-structure-}" "$?" "$(printf '%s\n' "$out" | grep -c '(ignored')" "$(printf '%s\n' "$out" | grep '^final state')"
  done
}
run hull "🔥️aec.building.energy/🕹️interactions/🚢️constructHull.json"
run wall "🔥️aec.building.energy/🕹️interactions/🚧️constructExternalWall.json"
run roof "🔥️aec.building.energy/🕹️interactions/🏠️constructRoof.json"
run baseplate "🔥️aec.building.energy/🕹️interactions/🧱️constructBasePlate.json"
run windows "🔥️aec.building.energy/🕹️interactions/🪟️constructWindows.json"
run column "🌉️aec.building/🕹️interactions/🏛️constructReinforc-411bd6.json"
run innerwall "🌉️aec.building/🕹️interactions/🚧️constructReinforc-e8fc67.json"
run outerwall "🌉️aec.building/🕹️interactions/🛡️constructReinforc-c38891.json"
run slab "🌉️aec.building/🕹️interactions/🧱️constructOneWayRe-72a083.json"
run line "📏️aec.building/🕹️interactions/🔣️constructLineElem-0d404b.json"
run surface "🗺️aec.building/🕹️interactions/🔣️constructSurfaceE-7da86f.json"
run solid "🧊️aec.building/🕹️interactions/🔣️constructSolidEle-105046.json"
