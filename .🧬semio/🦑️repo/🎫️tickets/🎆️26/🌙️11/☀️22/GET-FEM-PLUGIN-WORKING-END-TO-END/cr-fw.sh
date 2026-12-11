#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
cd "/c/semio/🧰️framework" || exit 2
mkdir -p /c/t/crtmp
export TMP='C:\t\crtmp' TEMP='C:\t\crtmp' TMPDIR='C:\t\crtmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\cr' CARGO_BUILD_BUILD_DIR='C:\t\cr' RUSTC_WRAPPER= RUST_MIN_STACK=134217728
cargo test -j 4 --config unstable.build-dir-new-layout=false "$@" > "$T/🗑️generated/cr/$LABEL.log" 2>&1
echo "rc=$?" >> "$T/🗑️generated/cr/$LABEL.log"
