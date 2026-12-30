#!/bin/sh
T=/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END
exec repo capacity run --memory=4096 --cpu=8 --jobs=6 -- sh "$T/frozen-check.sh" check -j 6 --offline --manifest-path '🌎️hub/Cargo.toml' -p semio-hub-raster-component --lib --target wasm32-wasip2 --profile release --keep-going
