#!/bin/sh
# 🔗️ Rebuilds the energy extension wasm (grant 3800 MB) through the heavy slot.
# Usage: stage-build-chain5.sh
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
WASM_MB=3800 ONLY='semio-s-plugin-cad-aec-energy-component' sh "$here/native-wasm-build.sh"; echo "ext5 exit $?"
