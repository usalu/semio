#!/bin/sh
# 🔁️ Rebuilds the hub before staging and running all four browser journeys.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
WASM_MB=${WASM_MB:-4400} ONLY_HUB=1 sh "$here/native-wasm-build.sh"
sh "$here/stage-all.sh"
echo "iteration done $(date +%T)"
