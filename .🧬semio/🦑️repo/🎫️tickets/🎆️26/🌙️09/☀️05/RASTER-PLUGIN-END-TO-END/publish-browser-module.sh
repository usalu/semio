#!/bin/sh
# 📤️ Browser module of the published raster component model, unoptimised (local proof only).
cd /Users/ueli/Documents/semio || exit 1
export SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_WASM_OPT=0 NATIVE_EXEC_TARGET=workspace:components
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
exec repo capacity run --memory=2048 --cpu=4 -- repo ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/native-exec.ts /Users/ueli/Documents/semio "$T/publish-browser-module.ts" publish raster '🌎️hub/🧩️compositions/🖨️raster/🧩️component/📦️packages/🦀️rust' /Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m/components/stages /Users/ueli/.l/raster/keep-release-3/work
