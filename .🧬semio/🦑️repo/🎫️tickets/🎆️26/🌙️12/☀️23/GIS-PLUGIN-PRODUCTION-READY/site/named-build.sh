#!/bin/sh
# 🏷️ Builds the component with function names in $GIS_COPY into $GIS_TARGET; ship.sh publishes it. Usage: named-build.sh [<jobs>]
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️23/GIS-PLUGIN-PRODUCTION-READY/site"
GIS_COPY="${GIS_COPY:-$HOME/.g/ui}" SEMIO_WASM_OPT=0 GIS_CARGO_HOME=$HOME/.g/cargo-home GIS_TARGET="${GIS_TARGET:-$HOME/.g/target-ui}" GIS_BUILD_CORES=${1:-4} GIS_FIXED_CORES=1 sh plain-cargo.sh rustc --release --keep-going --config "$HOME/.g/release.toml" -p semio-hub-gis-component --target wasm32-wasip2 --manifest-path 🌎️hub/Cargo.toml -- -C strip=none > ../🗑️generated/site/named.log 2>&1; echo "exit $?"; grep -aE "^error" -A9 ../🗑️generated/site/named.log | head -60 | cut -c1-220
