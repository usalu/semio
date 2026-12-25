#!/bin/sh
# 🔁️ Takes the live files of the gis app that the site bundles into the frozen copy. Usage: sync.sh
here="$(cd "$(dirname "$0")" && pwd)"; cd "$here/../../../../../../../.." || exit 1
E="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements"
set -- "$E/🧭️TiledMapHost" "$E/🗺️WorldTerrainLayer" "$E/🏛️ShellHost/🍞️transient-notice" "$E/🏛️ShellHost/🎚️shell-model/🟦️.tsx" "$E/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx" "🧰️framework/🔨️modules/🖱️ui/🔨️modules/🛟️chrome-safe-area/🟦️.tsx" "$@"
python3 "$here/clone.py" ~/.g/gis "$@" && python3 "$here/follow.py" ~/.g/gis "$@"
