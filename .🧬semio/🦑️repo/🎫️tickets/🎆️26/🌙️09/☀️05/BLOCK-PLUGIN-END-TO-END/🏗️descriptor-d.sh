#!/usr/bin/env bash
# 🛂️ After guest D: observe, memory layout, native descriptor, id check, and the pair into the frozen copy.
T=$(cd "$(dirname "$0")" && pwd); S=/private/tmp/claude-501/s/068211072079/scratchpad; F=$S/f; E=$S/evidence-d; C="🌎️hub/🧩️compositions/🧱️block/🧩️component"
B=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
W=$S/guest/wasm32-wasip2/release/semio_hub_block_component.wasm
G=$E SEMIO_LANGUAGE=en "$T/🏗️native-guest-observe.sh" | tail -1 || exit 1
shasum -a 256 $W | cut -c1-64; stat -f %z $W
python3 -I "$T/🐍️verify-guest-memory-layout.py" $W | tail -1 || exit 1
rm -rf $S/describe-d; mkdir -p $S/describe-d; cp $W $S/describe-d/nameless.wasm
$B "$T/🏗️strip-engine-names.ts" $F $S/describe-d/nameless.wasm | cut -c1-30
SEMIO_BUILD_MODE=release $S/emitter/release/semio-plugin-describe describe $S/describe-d/nameless.wasm --out $S/describe-d/out > $E/describe.log 2>&1 || { echo "describe failed"; tail -5 $E/describe.log; exit 1; }
python3 -I "$T/🐍️verify-descriptor-action-ids.py" "$S/describe-d/out/🔣️.json" $F || exit 1
cp -f "$S/describe-d/out/🔣️.json" "$S/describe-d/out/🛂️.descriptor.semio" "$F/$C/"
python3 -I "$T/🧊️scan-frozen-changes.py" "guest D descriptor" | tail -1
