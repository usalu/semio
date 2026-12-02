#!/bin/bash
export CARGO_TARGET_DIR='C:\t\bulkchk' CARGO_BUILD_BUILD_DIR='C:\t\bulkchk' RUST_MIN_STACK=134217728
cd "C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"
cargo check -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p semio-s-artifact-fem-3d > "$1" 2>&1
echo "EXIT $?" >> "$1"
