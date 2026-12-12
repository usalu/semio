#!/bin/bash
# usage: rt-fw.sh <log> <package> <cargo test args>
export CARGO_TARGET_DIR='C:\t\rt' CARGO_BUILD_BUILD_DIR='C:\t\rt' RUST_MIN_STACK=134217728 CARGO_INCREMENTAL=0
log="$1"; shift
cd /c/semio/🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️packages/🦀️rust || exit 1
cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' --config profile.dev.debug=0 --config profile.test.debug=0 "$@" > "$log" 2>&1
echo "rc=$?" >> "$log"
