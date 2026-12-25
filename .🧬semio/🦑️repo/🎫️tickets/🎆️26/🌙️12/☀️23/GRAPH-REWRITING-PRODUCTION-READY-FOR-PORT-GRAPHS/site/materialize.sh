#!/bin/sh
# 📦️ Turns the linked Trinity component into the published browser module of this site's state, with the shared pipeline of the GIS site. Usage: materialize.sh
. "$(dirname "$0")/env.sh"
"$bun" "$here/../../GIS-PLUGIN-PRODUCTION-READY/site/materialize.ts" trinity 🌎️hub/🧩️compositions/🔱️trinity/🧩️component/📦️packages/🦀️rust "$HOME/.g/target-rewrite/wasm32-wasip2/release/semio_hub_trinity_component.wasm"
