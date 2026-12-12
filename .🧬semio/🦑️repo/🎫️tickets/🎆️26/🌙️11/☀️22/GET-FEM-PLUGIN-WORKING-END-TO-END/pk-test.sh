#!/bin/bash
# usage: pk-test.sh <2d|3d> <log> [cargo test args incl. --test target and filter after --]
export CARGO_TARGET_DIR='C:\t\pk' CARGO_BUILD_BUILD_DIR='C:\t\pk' RUST_MIN_STACK=134217728 CARGO_INCREMENTAL=0
dim="$1"; shift; log="$1"; shift
if [ "$dim" = 2d ]; then d="◻️2d"; else d="🧊️3d"; fi
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/$d" || exit 1
cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --config profile.dev.debug=0 --config profile.test.debug=0 -p "semio-s-artifact-fem-$dim-editor" "$@" > "$log" 2>&1
echo "rc=$?" >> "$log"
