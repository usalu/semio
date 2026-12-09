#!/bin/sh
# Builds the Space and Stdio prototype components under a capacity grant and logs to the ticket.
ROOT=/Users/ueli/Documents/semio
T="$ROOT/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
cd "$ROOT" || exit 1
exec repo capacity run --memory=4000 --cpu=3 -- repo cargo --store=shared --configuration=prototype --parallelism=1 --lang=en -- build --manifest-path 🌎️hub/Cargo.toml -p semio-hub-space-component -p semio-hub-stdio-component --lib --target wasm32-wasip2 --profile prototype > "$T/🗑️generated/wasm-prerequisites-r78e.log" 2>&1
