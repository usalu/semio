#!/bin/sh
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../../../../.." && pwd)
toolchain="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
export PATH="$toolchain:$PATH" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_BUILD_RUSTC_WRAPPER=""
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" CARGO_TARGET_DIR="${NATIVE_TYPES_TARGET:-$here/🗑️generated/native-types/target}"
export CARGO_BUILD_BUILD_DIR="$CARGO_TARGET_DIR"
exec "$toolchain/cargo" "$@"
