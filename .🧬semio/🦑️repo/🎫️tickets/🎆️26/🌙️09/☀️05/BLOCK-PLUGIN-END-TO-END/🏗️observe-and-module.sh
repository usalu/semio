#!/usr/bin/env bash
# 🧩️ Records the finished guest build and turns it into the browser module under one capacity grant (no optimiser).
T=$(cd "$(dirname "$0")" && pwd); W=/Users/ueli/Documents/semio; F=/private/tmp/claude-501/s/068211072079/scratchpad/f; S=/private/tmp/claude-501/s/068211072079/scratchpad
export G=$S/evidence
"$T/🏗️native-guest-observe.sh" || exit 1
echo "component $(shasum -a 256 $S/guest/wasm32-wasip2/release/semio_hub_block_component.wasm | cut -c1-12)"
B=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
SEMIO_BUILD_MODE=release SEMIO_WASM_OPT=0 SEMIO_WORKSPACE_ROOT=$F SEMIO_NATIVE_TRANSPILE_BIN=$W/.cache/b/p/m/browser/release/tools/native-transpile/darwin/semio-native-transpile CARGO_HOME=$W/.cache/b/r/m/cargo/home \
 $B "$T/🏗️browser-module.ts" --wasm $S/guest/wasm32-wasip2/release/semio_hub_block_component.wasm --descriptor $S/describe/out --messages "$G/guest-messages.jsonl" --unit-graph "$G/guest-unit-graph.json" --built-at "$(cat "$G/guest-observed-at.txt")" --target-dir $S/guest
