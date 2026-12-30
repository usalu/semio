#!/bin/sh
# 🧵️ Links the dense crate alone into the small core module the browser's `offload` helpers run, with SIMD, reusing the
# component build's compiled dependencies. usage: 🐍️native-offload.sh [source tree] [output file]
# https://doc.rust-lang.org/cargo/commands/cargo-rustc.html
set -eu
T=$(cd "$(dirname "$0")" && pwd)
source="${1:-$HOME/.rb/rc-bdc1}"
out="${2:-$T/🗑️generated/28/speed/offload.wasm}"
tools="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
cd "$source/🌎️hub"
export PATH="$tools:$PATH" RUSTC="$tools/rustc" RUSTC_WRAPPER="" RUSTC_WORKSPACE_WRAPPER=""
export CARGO_TARGET_DIR="$HOME/.rb/t/native/t" CARGO_BUILD_BUILD_DIR="$HOME/.rb/t/native/b" LC_ALL=en_US.UTF-8
export CARGO_TARGET_WASM32_WASIP2_RUSTFLAGS="-C target-feature=+simd128"
mkdir -p "$(dirname "$out")"
/usr/bin/lockf -k "$T/🗑️generated/component-turn.lock" nice -n 5 "$tools/cargo" rustc --release --target wasm32-wasip2 -p semio-s-artifact-remodel-remodeling-dense --lib --crate-type cdylib --jobs "${SEMIO_JOBS:-4}" -- --cfg semio_offload_helper -C linker=rust-lld -C linker-flavor=wasm-ld -C link-arg=--no-entry
built="$CARGO_TARGET_DIR/wasm32-wasip2/release/semio_s_artifact_remodel_remodeling_dense.wasm"
cp "$built" "$out"
ls -l "$out"
