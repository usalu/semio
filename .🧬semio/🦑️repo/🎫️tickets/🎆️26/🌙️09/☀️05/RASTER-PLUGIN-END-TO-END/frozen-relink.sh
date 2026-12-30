#!/bin/sh
# 🔗️ The component pass of release-8 again over the recreated frozen tree: same closed workspace, lane, target, flags and toolchain.
I=/Users/ueli/.l/raster/o/3f08/x/p-3e0745ab/m
B=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
S=${RASTER_FROZEN_SOURCE:-/Users/ueli/.l/raster/o/3f08/c/3b342e67ed54}
L=$I/u/l/p4096de
cd "$S" || exit 1
export PATH="$B:$PATH" CARGO_HOME="$I/cargo/home" RUSTC="$B/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$L/t-ce555540" CARGO_BUILD_BUILD_DIR="$L" CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected CARGO_TERM_COLOR=never SEMIO_BUILD_MODE=release
exec "$B/cargo" ${CARGO_SUB:-build} -j ${JOBS:-6} --locked --offline --manifest-path "$S/.cache/w/6fae2defda/🌎️hub/Cargo.toml" -p semio-hub-raster-component --lib --target wasm32-wasip2 --profile release --keep-going --config /Users/ueli/.l/raster/keep-release-8/driver-profile.toml "$@"
