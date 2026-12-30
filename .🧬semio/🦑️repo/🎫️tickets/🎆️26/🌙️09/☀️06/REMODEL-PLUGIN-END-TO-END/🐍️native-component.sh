#!/bin/sh
# 🏗️ Compiles the release Remodel component with plain Cargo in a private target directory, so a source change rebuilds only its dependents.
# https://doc.rust-lang.org/cargo/reference/environment-variables.html
# Browsers only: adds wasm SIMD to the rustflags of .cargo/config.toml (environment arrays are appended to them). The in-repo
# interpreter rejects SIMD, so this component must not be run by native hosts that use it.
set -eu
source="${1:-$HOME/.rb/rc-bdc1}"
tools="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
cd "$source/🌎️hub"
export PATH="$tools:$PATH" RUSTC="$tools/rustc" RUSTC_WRAPPER="" RUSTC_WORKSPACE_WRAPPER=""
export CARGO_TARGET_DIR="$HOME/.rb/t/native/t" CARGO_BUILD_BUILD_DIR="$HOME/.rb/t/native/b" LC_ALL=en_US.UTF-8
export CARGO_TARGET_WASM32_WASIP2_RUSTFLAGS="-C target-feature=+simd128"
exec nice -n 5 "$tools/cargo" build --release --target wasm32-wasip2 -p semio-hub-remodel-component --jobs "${SEMIO_JOBS:-5}"
