#!/usr/bin/env bash
# 🔎️ Builds the FEM component like fem-wasm-pipeline.sh but keeps the wasm name section (strip = "none") so browser stack frames symbolize, then publishes it. Usage: symbolized-build.sh
T="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; R=/c/semio; G="$T/🗑️generated/pipe"
CFG="$(cygpath -m "/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️25/GET-FEM-3D-WORKING-END-TO-END-ON-EVERY-FEATURE/native-fem-profile.toml")"
export TMP='C:\t\wdtmp' TEMP='C:\t\wdtmp' TMPDIR='C:\t\wdtmp' CARGO_INCREMENTAL=0 CARGO_TARGET_DIR='C:\t\wd' CARGO_BUILD_BUILD_DIR='C:\t\wdb'
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= SEMIO_BUILD_MODE=prototype RUST_MIN_STACK=134217728 CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected
(cd "$R/🌎️hub" && cargo build --offline -j 4 --profile prototype --target wasm32-wasip2 -p semio-hub-fem-component --lib --config "$CFG" --config 'profile.prototype.strip="none"') > "$G/wasm-symbolized.log" 2>&1 || { echo "symbolized build failed"; tail -5 "$G/wasm-symbolized.log"; exit 1; }
bash "$T/fem-wasm-pipeline.sh" 1 --publish-only
