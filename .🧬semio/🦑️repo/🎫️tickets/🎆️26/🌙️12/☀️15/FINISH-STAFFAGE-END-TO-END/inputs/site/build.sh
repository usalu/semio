#!/usr/bin/env bash
cd "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/../.." || exit 1
export SEMIO_BUILD_MODE=release SEMIO_VITE_CACHE_DIRECTORY=/Users/ueli/Documents/semio/.cache/b/p/m/vite/staffage-site
cd /Users/ueli/Documents/semio
repo capacity run --memory=2400 -- timeout 2400 /Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun --smol "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/node_modules/vite/bin/vite.js" build --config "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/🏗️builder/🌐️vite/🟦️.ts" --mode release --root "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🌐️site"
echo "exit $?"
