#!/bin/sh
# 🗄️ Builds and materializes the stdio component gis depends on. Usage: stdio.sh
here="$(cd "$(dirname "$0")" && pwd)"; cd "$here" || exit 1
export GIS_TARGET="${GIS_TARGET:-$HOME/.g/target-gis}"
sh plain-cargo.sh build --release --keep-going --config "$HOME/.g/release.toml" -p semio-hub-stdio-component --target wasm32-wasip2 --manifest-path 🌎️hub/Cargo.toml > "$here/../🗑️generated/site/build-stdio.log" 2>&1 || { grep -E "^error" -A6 "$here/../🗑️generated/site/build-stdio.log" | grep -E "^error|-->" | cut -c1-300; exit 1; }
. "$here/env.sh"
"$bun" "$here/materialize.ts" stdio "$(dirname "$(grep -rl '^name = "semio-hub-stdio-component"' 🌎️hub/🧩️compositions/🗄️stdio --include=Cargo.toml)")" "$GIS_TARGET/wasm32-wasip2/release/semio_hub_stdio_component.wasm" > "$here/../🗑️generated/site/materialize-stdio.log" 2>&1
code=$?; tail -8 "$here/../🗑️generated/site/materialize-stdio.log" | cut -c1-500; exit $code
