#!/bin/sh
# 📦️ Packs a built component into an audited candidate; the caller holds the native-turn lock.
T="$(cd "$(dirname "$0")/.." && pwd)"; S="$T/🗑️generated/ship"; H="$T/🚢️ship"; mkdir -p "$S"; n="$1"
export SEMIO_OFFLOAD_WASM="$S/offload.wasm" SEMIO_REMODEL_RUN_DIR="$S/pack" BINARYEN_CORES=3
sh "$T/🐍️native-site.sh" "$S/component-$n.wasm" > "$S/site-$n.log" 2>&1; echo "site exit $?" >> "$S/site-$n.log"
