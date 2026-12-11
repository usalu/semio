#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
cd "/c/semio/🌎️hub/🧩️compositions/🏗️fem/🧩️component/📦️packages/🦀️rust" || exit 2
export TMP='C:\t\iatmp' TEMP='C:\t\iatmp' TMPDIR='C:\t\iatmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\ia' CARGO_BUILD_BUILD_DIR='C:\t\ia' RUSTC_WRAPPER= RUST_MIN_STACK=134217728
G="$T/🗑️generated/ia"
cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config unstable.build-dir-new-layout=false -p semio-hub-fem-component --lib "$@" -- --nocapture --test-threads=1 > "$G/hub-$LABEL.log" 2>&1
echo "rc=$?" >> "$G/hub-$LABEL.log"
