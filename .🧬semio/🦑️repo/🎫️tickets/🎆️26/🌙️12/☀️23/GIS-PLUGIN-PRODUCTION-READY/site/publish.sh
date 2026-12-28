#!/bin/sh
# 📤️ Transpiles, describes and publishes the compiled gis component without compiling it again. Usage: publish.sh
here="$(cd "$(dirname "$0")" && pwd)"
. "$here/env.sh"
"$bun" "$here/materialize.ts" gis "🌎️hub/🧩️compositions/🌍️gis/🧩️component/📦️packages/🦀️rust" "$GIS_TARGET/wasm32-wasip2/release/semio_hub_gis_component.wasm" > "$here/../🗑️generated/site/materialize-gis.log" 2>&1
