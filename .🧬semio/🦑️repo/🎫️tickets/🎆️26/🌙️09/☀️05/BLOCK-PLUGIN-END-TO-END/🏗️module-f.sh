#!/usr/bin/env bash
# 🧩️ Turns the finished guest F into the browser module that every further site build of the frozen copy reads.
T=$(cd "$(dirname "$0")" && pwd); W=/Users/ueli/Documents/semio; S=/private/tmp/claude-501/s/068211072079/scratchpad; F=$S/f; E=$S/evidence-f
B=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
export SEMIO_LANGUAGE=en
SEMIO_BUILD_MODE=release SEMIO_WASM_OPT=0 SEMIO_WORKSPACE_ROOT=$F SEMIO_NATIVE_TRANSPILE_BIN=$S/transpiler/release/semio-native-transpile CARGO_HOME=$W/.cache/b/r/m/cargo/home $B "$T/🏗️browser-module.ts" --wasm $S/guest/wasm32-wasip2/release/semio_hub_block_component.wasm --descriptor $S/describe-f/out --messages $E/guest-messages.jsonl --unit-graph $E/guest-unit-graph.json --built-at "$(cat $E/guest-observed-at.txt)" --target-dir $S/guest > $E/browser-module.log 2>&1 || { echo "module failed"; tail -3 $E/browser-module.log | cut -c1-300; exit 1; }
grep -a '^\[browser-module' $E/browser-module.log | tail -2 | cut -c1-160
