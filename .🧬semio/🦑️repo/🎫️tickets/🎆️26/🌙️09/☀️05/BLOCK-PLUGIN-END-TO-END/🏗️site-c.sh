#!/usr/bin/env bash
# 🌐️ Guest C to site-c: browser module, production Vite build and publisher, in one memory grant.
T=$(cd "$(dirname "$0")" && pwd); W=/Users/ueli/Documents/semio; S=/private/tmp/claude-501/s/068211072079/scratchpad; F=$S/f; E=$S/evidence-c
B=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
export SEMIO_LANGUAGE=en; : > "$E/site-c.started"
SEMIO_BUILD_MODE=release SEMIO_WASM_OPT=0 SEMIO_WORKSPACE_ROOT=$F SEMIO_NATIVE_TRANSPILE_BIN=$S/transpiler/release/semio-native-transpile CARGO_HOME=$W/.cache/b/r/m/cargo/home $B "$T/🏗️browser-module.ts" --wasm $S/guest/wasm32-wasip2/release/semio_hub_block_component.wasm --descriptor $S/describe-c/out --messages $E/guest-messages.jsonl --unit-graph $E/guest-unit-graph.json --built-at "$(cat $E/guest-observed-at.txt)" --target-dir $S/guest > $E/browser-module.log 2>&1 || { echo "module failed"; tail -3 $E/browser-module.log | cut -c1-300; exit 1; }
grep -a '^\[browser-module' $E/browser-module.log | tail -2 | cut -c1-160
while [ -e "$E/HOLD" ]; do sleep 5; done
(cd $F && SEMIO_IMPORT_HASHES=$E/import-graph-before-vite.sha256 $B "$T/🔎️source-imports.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🚀️entry/🟦️.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🏗️builder/🌐️vite/"*.ts > $E/import-walk.log)
/usr/bin/time -l "$T/🏗️vite-frozen.sh" $S/vite-out-c > $E/vite.log 2> $E/vite.time || { echo "vite failed"; grep -a -A8 'error during' $E/vite.time | head -12 | cut -c1-400; exit 1; }
grep -a 'Staged\|built in' $E/vite.log
rm -rf $S/site-c
(cd $F && SEMIO_WORKSPACE_ROOT=$F SEMIO_BUILD_MODE=release SEMIO_STATIC_SITE=1 $B "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts" publish --build $S/vite-out-c --contribution '✏️s/🧑‍💻dev/🎭️variants/🧱️block/🧬️schema/🔣️.json' --variants block2d,block3d,block5d --destination $S/site-c > $E/publish.log 2>&1) || { echo "publish failed"; grep -a -i error $E/publish.log | head | cut -c1-400; exit 1; }
grep -a '^Published' $E/publish.log
(cd $F && SEMIO_IMPORT_HASHES=$E/import-graph-after-vite.sha256 $B "$T/🔎️source-imports.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🚀️entry/🟦️.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🏗️builder/🌐️vite/"*.ts > /dev/null)
echo "import graph changed during build: $(diff $E/import-graph-before-vite.sha256 $E/import-graph-after-vite.sha256 | grep -c '^>')"
shasum -a 256 $S/site-c/.semio-site.json
