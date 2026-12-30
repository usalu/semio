#!/usr/bin/env bash
# 🛂️ After guest F: observe, memory layout, native descriptor, id check, and the pair into the frozen copy.
T=$(cd "$(dirname "$0")" && pwd); S=/private/tmp/claude-501/s/068211072079/scratchpad; F=$S/f; E=$S/evidence-f; C="🌎️hub/🧩️compositions/🧱️block/🧩️component"
B=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
W=$S/guest/wasm32-wasip2/release/semio_hub_block_component.wasm
G=$E SEMIO_LANGUAGE=en "$T/🏗️native-guest-observe.sh" | tail -1 || exit 1
shasum -a 256 $W | cut -c1-64; stat -f %z $W
python3 -I "$T/🐍️verify-guest-memory-layout.py" $W | tail -1 || exit 1
rm -rf $S/describe-f; mkdir -p $S/describe-f; cp $W $S/describe-f/nameless.wasm
$B "$T/🏗️strip-engine-names.ts" $F $S/describe-f/nameless.wasm | cut -c1-30
SEMIO_BUILD_MODE=release $S/emitter/release/semio-plugin-describe describe $S/describe-f/nameless.wasm --out $S/describe-f/out > $E/describe.log 2>&1 || { echo "describe failed"; tail -5 $E/describe.log; exit 1; }
python3 -I "$T/🐍️verify-descriptor-action-ids.py" "$S/describe-f/out/🔣️.json" $F || exit 1
cp -f "$S/describe-f/out/🔣️.json" "$S/describe-f/out/🛂️.descriptor.semio" "$F/$C/"
python3 -I "$T/🧊️scan-frozen-changes.py" "guest F descriptor" | tail -1
