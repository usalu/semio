#!/bin/sh
# 🕸️ Links the node graph engine in the frozen copy and publishes it into this site's state. Usage: node-graph-engine.sh
T="$(cd "$(dirname "$0")" && pwd)"; G="$(cd "$T/../../GIS-PLUGIN-PRODUCTION-READY/site" && pwd)"
cd "$G" || exit 1
GIS_TARGET="$HOME/.g/engine-target" sh plain-cargo.sh build --release --keep-going --config "$HOME/.g/engine.toml" -p semio-os-node-graph-component --target wasm32-unknown-unknown --manifest-path Cargo.toml > "$T/../🗑️generated/site/build-node-graph.log" 2>&1 || { grep -aE -A8 '^error' "$T/../🗑️generated/site/build-node-graph.log" | head -60; exit 1; }
sh "$T/run.sh" bun "$T/engine.ts" "$HOME/.g/engine-target/wasm32-unknown-unknown/release" "$HOME/.g/tools/bin/wasm-bindgen" graph
