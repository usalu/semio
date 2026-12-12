#!/bin/bash
# usage: pk-check.sh <2d|3d> <log>
export CARGO_TARGET_DIR='C:\t\pk' CARGO_BUILD_BUILD_DIR='C:\t\pk' RUST_MIN_STACK=134217728 CARGO_INCREMENTAL=0
dim="$1"; log="$2"
if [ "$dim" = 2d ]; then d="◻️2d"; else d="🧊️3d"; fi
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/$d" || exit 1
cargo check -j 3 --tests --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' -p "semio-s-artifact-fem-$dim-editor" > "$log" 2>&1
echo "rc=$?" >> "$log"
