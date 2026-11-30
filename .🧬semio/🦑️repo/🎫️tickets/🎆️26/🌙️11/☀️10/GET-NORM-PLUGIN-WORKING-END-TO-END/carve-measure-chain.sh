#!/bin/bash
T="$(cd "$(dirname "$0")" && pwd)"
"$T/carve-en1997-energy-run.sh" en1997-wasm 2663 "/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997" build --offline --locked -p semio-s-artifact-norm-en1997-mutations --target wasm32-wasip2
"$T/carve-en1997-energy-run.sh" energy-wasm 2663 "/Users/ueli/Documents/semio/🌎️hub" build --offline --locked -p semio-hub-norm-energy-din18599-editor -p semio-hub-norm-energy-din18599-viewer -p semio-hub-norm-energy --target wasm32-wasip2
