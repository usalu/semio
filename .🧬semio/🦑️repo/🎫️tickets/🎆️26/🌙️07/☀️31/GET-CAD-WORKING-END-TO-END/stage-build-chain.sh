#!/bin/sh
# 🔗️ Builds the three remaining cad extension wasm, then the hub wasm, with a smaller memory grant (the host rarely has 8.4 GB spare).
# Usage: stage-build-chain.sh
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
export WASM_MB=${WASM_MB:-3800}
ONLY='semio-s-plugin-cad-spatial-shape-component semio-s-plugin-cad-aec-structure-component semio-s-plugin-cad-aec-energy-component' sh "$here/native-wasm-build.sh"; echo "ext exit $?"
WASM_MB=4400 ONLY_HUB=1 sh "$here/native-wasm-build.sh"; echo "hub exit $?"
