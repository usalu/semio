#!/bin/sh
# Builds one engine inside the bundle tree from the tree's own sources, and ends its own build when the disk runs short:
# sh build-engines-tree.sh <editor|surface|graph>
set -m
tree="$HOME/.l/raster-bundle"
ticket="$(cd "$(dirname "$0")/.." && pwd)"
bun=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)
export SEMIO_LAND_CACHE="$HOME/.l/raster" SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release S_DATA_DIR=/semio
case "$1" in
  editor) package="🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust" ;;
  surface) package="🧰️framework/🔨️modules/🗺️surface/📦️packages/🦀️rust" ;;
  graph) package="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🕸️NodeGraph/📦️packages/🦀️rust" ;;
  *) echo "usage: build-engines-tree.sh <editor|surface|graph>" >&2; exit 2 ;;
esac
# No downloads: tools come from this Mac's installs, cargo is offline, and every fetch is pointed at a closed port so it fails.
export SEMIO_TOOL_WASM_BINDGEN="$tree/.cache/b/r/m/cargo/home/bin/wasm-bindgen"
SEMIO_WASM_OPT_BIN=$(ls "$tree"/.cache/b/t/m/binaryen/130/*/bin/wasm-opt)
export SEMIO_WASM_OPT_BIN CARGO_NET_OFFLINE=true RUSTUP_AUTO_INSTALL=0 RUSTUP_DIST_SERVER=http://127.0.0.1:9 SEMIO_UNIT_CACHE_REMOTE=off
export HTTP_PROXY=http://127.0.0.1:9 HTTPS_PROXY=http://127.0.0.1:9 ALL_PROXY=http://127.0.0.1:9 http_proxy=http://127.0.0.1:9 https_proxy=http://127.0.0.1:9 NO_PROXY=127.0.0.1,localhost
cd "$tree" || exit 1
echo "building $1 at $(date +%T), free $(df -g . | tail -1 | awk '{print $4}') GiB"
"$bun" "$ticket/site/launch.ts" "$tree" "$package/📜️script.ts" wasm &
build=$!
while kill -0 "$build" 2>/dev/null; do
  free=$(df -g . | tail -1 | awk '{print $4}')
  if [ "$free" -lt 6 ]; then echo "disk at $free GiB: ending my build"; kill -TERM -- "-$build"; break; fi
  sleep 10
done
wait "$build"
status=$?
echo "finished $1 at $(date +%T) with status $status, free $(df -g . | tail -1 | awk '{print $4}') GiB"
exit "$status"
