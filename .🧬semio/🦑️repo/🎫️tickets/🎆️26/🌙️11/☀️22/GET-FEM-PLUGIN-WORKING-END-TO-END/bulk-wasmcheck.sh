#!/bin/bash
export CARGO_TARGET_DIR='C:\t\bulkchk' CARGO_BUILD_BUILD_DIR='C:\t\bulkchk' RUST_MIN_STACK=134217728
cd "C:/semio/🌎️hub"
cargo check --offline -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p semio-hub-fem-component --target wasm32-wasip2 > "$1" 2>&1
echo "EXIT $?" >> "$1"
