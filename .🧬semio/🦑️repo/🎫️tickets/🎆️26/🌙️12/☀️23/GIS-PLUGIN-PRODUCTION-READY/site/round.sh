#!/bin/sh
# 🔁️ One round of the gis component: compile, transpile, describe. Usage: round.sh (SEMIO_WASM_OPT=0 skips the optimizer)
here="$(cd "$(dirname "$0")" && pwd)"
export GIS_TARGET="${GIS_TARGET:-$HOME/.g/target-gis}"
sh "$here/gis.sh" || { echo "compile failed"; grep -E "^error" -A6 "$here/../🗑️generated/site/build-gis.log" | grep -E "^error|-->" | cut -c1-300; exit 1; }
. "$here/env.sh"
"$bun" "$here/materialize.ts" gis "🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust" "$GIS_TARGET/wasm32-wasip2/release/semio_hub_gis_component.wasm" > "$here/../🗑️generated/site/materialize-gis.log" 2>&1
code=$?; grep -aE "PluginAssemblyError|Fault|transpile:|optimize:|describe:|MB|published|Error:" "$here/../🗑️generated/site/materialize-gis.log" | cut -c1-500 | tail -12; exit $code
