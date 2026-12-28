#!/bin/sh
# 🌍️ Builds the gis component in the frozen copy, all errors in one pass. Usage: gis.sh
here="$(cd "$(dirname "$0")" && pwd)"; cd "$here" || exit 1
exec sh plain-cargo.sh build --release --keep-going --config "$HOME/.g/release.toml" -p semio-hub-gis-component --target wasm32-wasip2 --manifest-path 🌎️hub/Cargo.toml > "$here/../🗑️generated/site/build-gis.log" 2>&1
