#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
cd /c/semio/🧰️framework || exit 2
export TMP='C:\t\rltmp' TEMP='C:\t\rltmp' TMPDIR='C:\t\rltmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\rl' CARGO_BUILD_BUILD_DIR='C:\t\rl' RUSTC_WRAPPER= RUST_MIN_STACK=134217728
G="$T/🗑️generated/rl"
P="$1"; shift
cargo test -j 4 --config unstable.build-dir-new-layout=false --config profile.dev.debug=0 --config profile.test.debug=0 -p "$P" "$@" > "$G/fw-$LABEL.log" 2>&1
echo "rc=$?" >> "$G/fw-$LABEL.log"
