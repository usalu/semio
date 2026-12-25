#!/bin/bash
# 📦️ Bundles the raster site from the components and engines already built: bash site-release-bundle.sh
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_STATIC_SITE=1 S_DATA_DIR=/semio SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release
HERE=$(cd "$(dirname "$0")" && pwd)
cd /private/tmp/p6/app || exit 2
export SITE_PLUGIN_CATALOG="$PWD/.cache/b/p/m/browser/release/sessions/raster"
exec repo "$HERE/site/launch.ts" "$PWD" "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📜️script.ts" build raster react release
