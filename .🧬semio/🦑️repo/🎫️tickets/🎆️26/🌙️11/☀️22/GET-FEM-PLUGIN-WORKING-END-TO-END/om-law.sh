#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
export TMP='C:\t\omtmp' TEMP='C:\t\omtmp' TMPDIR='C:\t\omtmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\om' CARGO_BUILD_BUILD_DIR='C:\t\om' RUSTC_WRAPPER= RUST_MIN_STACK=134217728
CF=(--config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config unstable.build-dir-new-layout=false)
cd "/c/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️builder/🔌️program/📦️packages/🦀️rust"
cargo test -j 3 "${CF[@]}" -p semio-plugin-plugin-program --lib surface_context 2>&1 | grep "^test \|test result\|^error\|panicked" | tail -40 > "$T/🗑️generated/om/om-law2.log"
echo "rc=done" >> "$T/🗑️generated/om/om-law2.log"
