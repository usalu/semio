#!/bin/sh
# 📤️ Browser module of the relinked raster component: transpile, optimize, bridge, receipts, probe, publish.
cd /Users/ueli/Documents/semio || exit 1
export SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off NATIVE_EXEC_TARGET=workspace:components
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
K=/Users/ueli/.l/raster/keep-relink
candidate=${RASTER_RELINK_CANDIDATE:-$K}
source=${RASTER_FROZEN_SOURCE:-/Users/ueli/.l/raster/o/3f08/c/3b342e67ed54}
export RASTER_LINK_SOURCE_ROOT="$source/.cache/w/6fae2defda"
export RASTER_LINK_DEP_INFO=/Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m/u/l/p4096de/t-ce555540/wasm32-wasip2/release/semio_hub_raster_component.d
export RASTER_LINK_PROFILE=/Users/ueli/.l/raster/keep-release-8/driver-profile.toml
export RASTER_LINK_LOCK="$RASTER_LINK_SOURCE_ROOT/🌎️hub/Cargo.lock"
set -- repo ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/native-exec.ts /Users/ueli/Documents/semio "$T/publish-relinked-module.ts" publish raster '🌎️hub/🧩️compositions/🖨️raster/🧩️component/📦️packages/🦀️rust' /Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m/components/stages "$candidate/work" "$source" "$candidate/component.wasm" "$candidate/describe" "$K/previous/🧾️sources.json"
memory=${RASTER_PUBLISH_ADMISSION_MB:-2048}
if [ "$memory" = 0 ]; then
    exec "$@"
fi
exec repo capacity run "--memory=$memory" --cpu=6 -- "$@"
