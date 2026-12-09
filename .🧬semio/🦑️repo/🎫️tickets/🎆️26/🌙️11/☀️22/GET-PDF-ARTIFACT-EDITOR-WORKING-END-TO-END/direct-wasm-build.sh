#!/bin/sh
# Direct component wasm build (no Nx): same cargo pass the plugin build plan runs, through the repo cargo gate.
cd "$(dirname "$0")/../../../../../../.." || exit 1
export RUST_MIN_STACK=67108864 SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never
exec repo cargo --store=shared --configuration=prototype --parallelism=1 --lang=en -- build --manifest-path 🌎️hub/Cargo.toml -p semio-hub-stdio-pdf-1-4-component -p semio-hub-stdio-pdf-1-7-editors-component -p semio-hub-stdio-pdf-1-7-viewers-component --lib --target wasm32-wasip2 --profile prototype
