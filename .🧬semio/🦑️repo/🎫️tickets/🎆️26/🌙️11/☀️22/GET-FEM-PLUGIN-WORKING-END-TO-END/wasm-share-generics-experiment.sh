#!/usr/bin/env bash
# 🧪 Single-lane wasm build of two heavy host crates with share-generics, to measure cross-crate instance dedupe (usage: wasm-share-generics-experiment.sh <lane-suffix> <extra rustflags...>)
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; L="$1"; shift; G="$T/🗑️generated/wasm-size"; mkdir -p "$G" "/c/t/wx$L" /c/t/wxtmp
export TMP='C:\t\wxtmp' TEMP='C:\t\wxtmp' TMPDIR='C:\t\wxtmp' CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR="C:\t\wx$L" CARGO_BUILD_BUILD_DIR="C:\t\wx$L"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= SEMIO_BUILD_MODE=prototype RUST_MIN_STACK=134217728
export CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected
export RUSTFLAGS="-Z threads=0 -C link-arg=--max-memory=536870912 -C link-arg=-zstack-size=8388608 $*"
cd /c/semio/🌎️hub && cargo build --offline -j 3 --manifest-path /c/semio/🌎️hub/Cargo.toml --profile browser --target wasm32-wasip2 -p semio-plugin-actor-input-wire -p semio-plugin-actor-input-decoder --lib --config "$(cygpath -m "$T/native-fem-fast-profile.toml")" --config build.rustc=\"rustc\" --config build.rustc-wrapper=\"\" --config unstable.build-dir-new-layout=false > "$G/exp$L.log" 2>&1
echo "rc=$?" >> "$G/exp$L.log"
