#!/bin/bash
# usage: pu-2d-test.sh <log> -- cargo test args after --config flags
export CARGO_TARGET_DIR='C:\t\pp' CARGO_BUILD_BUILD_DIR='C:\t\pp' RUST_MIN_STACK=134217728
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d" || exit 1
log="$1"; shift
cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --config profile.dev.debug=0 --config profile.test.debug=0 "$@" > "$log" 2>&1
echo "rc=$?" >> "$log"
