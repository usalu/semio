#!/bin/sh
# Rebuilds the surface, editor and graph engines from live, one at a time, each only after live still equals the bundle tree
# over everything they compile from; then requires every method the interface declares. Run from the workspace root.
set -e
tree="$HOME/.l/raster-bundle"
ticket="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
export SEMIO_LAND_CACHE="$HOME/.l/raster" SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release S_DATA_DIR=/semio
for package in \
  "🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust" \
  "🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust" \
  "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust"; do
  "$bun" "$ticket/site/engine-closure.ts" "$tree"
  echo "building $package at $(date +%T)"
  repo "$ticket/site/launch.ts" "$PWD" "$package/📜️script.ts" wasm
  echo "built at $(date +%T)"
done
"$bun" "$ticket/site/engine-closure.ts" "$tree"
"$bun" "$ticket/site/engine-methods.ts" "$tree" "$PWD/.cache/b/p/m/browser/release/wasm-packages"
