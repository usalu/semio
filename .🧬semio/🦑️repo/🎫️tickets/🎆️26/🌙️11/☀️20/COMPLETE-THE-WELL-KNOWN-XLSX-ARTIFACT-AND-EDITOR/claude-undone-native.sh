#!/bin/zsh
T=${0:A:h}; G=$T/🗑️generated/claude-undone; mkdir -p $G
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$G/target CARGO_BUILD_BUILD_DIR=$G/build
export CARGO_BUILD_JOBS=3 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
export CARGO_ENCODED_RUSTFLAGS=$(printf -- "-Z\x1fthreads=1")
export PATH=$(echo ~/.rustup/toolchains/nightly-*/bin):$PATH
cd /Users/ueli/Documents/semio || exit 1
cargo test -p semio-plugin-tests-14-2 --lib -j 3 -- undone_edit_row "$@"
