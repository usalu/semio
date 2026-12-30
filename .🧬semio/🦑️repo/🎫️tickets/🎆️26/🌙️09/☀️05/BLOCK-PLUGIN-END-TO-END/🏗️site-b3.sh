#!/usr/bin/env bash
# 🌐️ Site B3: the module, cores and engines of guest B, the frozen copy's current TypeScript; production Vite and publisher only.
T=$(cd "$(dirname "$0")" && pwd); S=/private/tmp/claude-501/s/068211072079/scratchpad; F=$S/f; E=$S/evidence-b3
B=$HOME/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
export SEMIO_LANGUAGE=en; : > "$E/started"
(cd $F && SEMIO_IMPORT_HASHES=$E/import-graph-before-vite.sha256 $B "$T/🔎️source-imports.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🚀️entry/🟦️.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🏗️builder/🌐️vite/"*.ts > $E/import-walk.log)
/usr/bin/time -l "$T/🏗️vite-frozen.sh" $S/vite-out-b3 > $E/vite.log 2> $E/vite.time; x=$?
[ $x = 0 ] || { echo "vite exit $x"; grep -a -A8 'error during' $E/vite.time | head -12 | cut -c1-400; exit $x; }
grep -a 'Staged\|built in' $E/vite.log; grep 'maximum resident' $E/vite.time
rm -rf $S/site-b3
(cd $F && SEMIO_WORKSPACE_ROOT=$F SEMIO_BUILD_MODE=release SEMIO_STATIC_SITE=1 $B "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📜️script.ts" publish --build $S/vite-out-b3 --contribution '✏️s/🧑‍💻dev/🎭️variants/🧱️block/🧬️schema/🔣️.json' --variants block2d,block3d,block5d --destination $S/site-b3 > $E/publish.log 2>&1) || { echo "publish failed"; grep -a -i error $E/publish.log | head | cut -c1-400; exit 1; }
grep -a '^Published' $E/publish.log
(cd $F && SEMIO_IMPORT_HASHES=$E/import-graph-after-vite.sha256 $B "$T/🔎️source-imports.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🚀️entry/🟦️.ts" "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🏗️builder/🌐️vite/"*.ts > /dev/null)
echo "import graph changed during build: $(diff $E/import-graph-before-vite.sha256 $E/import-graph-after-vite.sha256 | grep -c '^>')"
shasum -a 256 $S/site-b3/.semio-site.json
