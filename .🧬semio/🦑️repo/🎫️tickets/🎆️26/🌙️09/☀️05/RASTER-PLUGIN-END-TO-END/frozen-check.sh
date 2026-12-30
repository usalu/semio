#!/bin/sh
# 🧊️ Pinned cargo over the frozen copy (~/.l/raster/check), target inside the raster compiler image; arguments go to cargo.
I=/Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m
B=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
cd "${RASTER_TEST_SOURCE:-/Users/ueli/.l/raster/check}" || exit 1
export PATH="$B:$PATH" CARGO_HOME="$I/cargo/home" CARGO_TARGET_DIR="${RASTER_TEST_TARGET:-$I/check/t}" CARGO_BUILD_BUILD_DIR="${RASTER_TEST_BUILD:-$I/check/b}" RUSTC="$B/rustc" RUSTC_WRAPPER="" CARGO_INCREMENTAL=0
exec "$B/cargo" "$@"
