#!/usr/bin/env bash
# 🧪 Native tests of the retirement crates after the field-pair outlining (lane C:\t\bl, -j 3).
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/wasm-size"
export TMP='C:\t\bltmp' TEMP='C:\t\bltmp' TMPDIR='C:\t\bltmp' CARGO_INCREMENTAL=0 CARGO_TARGET_DIR='C:\t\bl' CARGO_BUILD_BUILD_DIR='C:\t\bl'
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= SEMIO_BUILD_MODE=prototype RUST_MIN_STACK=134217728
cd /c/semio/🧰️framework && cargo test --offline -j 3 --manifest-path /c/semio/🧰️framework/Cargo.toml "$@" --config build.rustc=\"rustc\" --config build.rustc-wrapper=\"\" --config unstable.build-dir-new-layout=false > "$G/native-test.log" 2>&1
echo "rc=$?" >> "$G/native-test.log"
