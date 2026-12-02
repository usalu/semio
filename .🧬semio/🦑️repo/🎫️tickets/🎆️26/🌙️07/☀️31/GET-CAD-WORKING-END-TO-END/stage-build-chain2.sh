#!/bin/sh
# 🔗️ After the hub build ended, builds the three remaining cad extension wasm with a reduced grant.
# Usage: stage-build-chain2.sh
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
while ! grep -q "hub exit" "$here/🗑️generated/stage-build.log"; do sleep 20; done
WASM_MB=3800 ONLY='semio-s-plugin-cad-spatial-shape-component semio-s-plugin-cad-aec-structure-component semio-s-plugin-cad-aec-energy-component' sh "$here/native-wasm-build.sh"; echo "ext2 exit $?"
