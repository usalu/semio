#!/bin/sh
# 🏷️ Named copy of the published module for profiling: cores optimised with their names kept, written to a scratch folder, nothing published.
cd /Users/ueli/Documents/semio || exit 1
export SEMIO_PLUGIN_SYMBOLS=1 NAMED_ONLY=/Users/ueli/.l/raster/keep-relink/named/module SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off NATIVE_EXEC_TARGET=workspace:components
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
K=/Users/ueli/.l/raster/keep-relink
exec repo capacity run --memory=2048 --cpu=6 -- repo ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/native-exec.ts /Users/ueli/Documents/semio "$T/publish-relinked-module.ts" publish raster '🌎️hub/🧩️compositions/🖨️raster/🧩️component/📦️packages/🦀️rust' /Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m/components/stages $K/named/work /Users/ueli/.l/raster/o/3f08/c/3b342e67ed54 $K/named/component.wasm $K/describe "$K/previous/🧾️sources.json"
