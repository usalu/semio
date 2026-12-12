#!/bin/bash
# usage: dg-test.sh <2d|3d> <log> <cargo test args after the fixed flags>
export CARGO_TARGET_DIR='C:\t\dg' CARGO_BUILD_BUILD_DIR='C:\t\dg' RUST_MIN_STACK=134217728 CARGO_INCREMENTAL=0
dim="$1"; shift; log="$1"; shift
if [ "$dim" = 2d ]; then d="◻️2d"; else d="🧊️3d"; fi
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/$d" || exit 1
cargo test -j 2 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --config profile.dev.debug=0 --config profile.test.debug=0 "$@" > "$log" 2>&1
echo "rc=$?" >> "$log"
