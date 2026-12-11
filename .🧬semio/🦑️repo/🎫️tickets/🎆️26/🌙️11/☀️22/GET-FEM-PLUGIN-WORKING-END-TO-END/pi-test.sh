#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
cd "/c/semio/🌎️hub/🧩️compositions/🏗️fem/📦️packages/🦀️rust" || exit 2
export TMP='C:\t\pitmp' TEMP='C:\t\pitmp' TMPDIR='C:\t\pitmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\pi' CARGO_BUILD_BUILD_DIR='C:\t\pi' RUSTC_WRAPPER= RUST_MIN_STACK=134217728
[ -n "$TRACE" ] && export SEMIO_PAGE_TRACE=1
mkdir -p /c/t/pitmp
cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config profile.dev.debug=0 --config profile.test.debug=0 --config 'unstable.build-dir-new-layout=false' -p semio-hub-fem --lib "$@" -- --nocapture --test-threads=1 > "$T/🗑️generated/pi/pi-$LABEL.log" 2>&1
echo "rc=$?" >> "$T/🗑️generated/pi/pi-$LABEL.log"
