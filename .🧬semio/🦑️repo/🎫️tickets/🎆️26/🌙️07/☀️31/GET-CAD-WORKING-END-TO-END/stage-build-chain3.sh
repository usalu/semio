#!/bin/sh
# 🔗️ Builds the three remaining cad extension wasm with a reduced grant.
# Usage: stage-build-chain3.sh
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
WASM_MB=3800 ONLY='semio-s-plugin-cad-spatial-shape-component semio-s-plugin-cad-aec-structure-component semio-s-plugin-cad-aec-energy-component' sh "$here/native-wasm-build.sh"; echo "ext3 exit $?"
