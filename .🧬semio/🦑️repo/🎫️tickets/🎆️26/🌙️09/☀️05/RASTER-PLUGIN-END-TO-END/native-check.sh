#!/bin/sh
# 🔎️ Keep-going type check of the raster component closure for wasm32-wasip2 under the release configuration.
cd /Users/ueli/Documents/semio || exit 1
export SEMIO_LAND_CACHE=/Users/ueli/.l/raster SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off
exec repo cargo --store=shared --configuration=release --parallelism=6 -- check --manifest-path '🌎️hub/Cargo.toml' -p semio-hub-raster-component --lib --target wasm32-wasip2 --keep-going
