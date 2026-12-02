#!/bin/sh
# 🔗️ Builds the structure and energy extension wasm (grant 3800 MB) through the heavy slot.
# Usage: stage-build-chain4.sh
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
WASM_MB=3800 ONLY='semio-s-plugin-cad-aec-structure-component semio-s-plugin-cad-aec-energy-component' sh "$here/native-wasm-build.sh"; echo "ext4 exit $?"
