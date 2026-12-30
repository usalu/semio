#!/usr/bin/env bash
# ⚡️ Production Vite build of the Block site entry from the frozen copy, without the managed publisher: vite-frozen.sh <out folder>
F=/private/tmp/claude-501/s/068211072079/scratchpad/f; cd "$F" || exit 1
export SEMIO_WORKSPACE_ROOT=$F SEMIO_BUILD_MODE=release SEMIO_STATIC_SITE=1 SEMIO_PLUGIN=block2d SEMIO_RENDERER=react SEMIO_LANGUAGE=en SEMIO_VITE_CACHE_DIRECTORY=$F/.cache/b/p/m/vite-cache NODE_OPTIONS=--max-old-space-size=4096 UV_THREADPOOL_SIZE=2 RAYON_NUM_THREADS=2 TOKIO_WORKER_THREADS=2
exec node --experimental-transform-types --max-old-space-size=2300 --max-semi-space-size=16 node_modules/vite/bin/vite.js build --config "✏️s/🧑‍💻dev/🎭️variants/🧱️block/🏗️builder/🌐️vite/🟦️.ts" --configLoader native --mode release --outDir "$1" --emptyOutDir
