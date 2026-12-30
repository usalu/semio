#!/bin/sh
# 🏗️ Governed release describe of the raster component: compile, optimize, transpile, publish.
cd /Users/ueli/Documents/semio || exit 1
sh .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/release-dry-run.sh /Users/ueli/Documents/semio || exit 1
export SEMIO_LAND_CACHE=/Users/ueli/.l/raster SEMIO_BUILD_MODE=release SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off NATIVE_EXEC_TARGET=workspace:components
exec repo capacity run --memory=2048 --cpu=6 --jobs=6 -- repo ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/native-exec.ts /Users/ueli/Documents/semio '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📜️script.ts' components describe raster --profile release --facet browser
