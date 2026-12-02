#!/usr/bin/env bash
set -eu

root=$PWD
ticket="$(cd "$(dirname "$0")" && pwd)"
output="$ticket/🗑️generated"
toolchain="$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin"
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0
export RUST_MIN_STACK=134217728 RUSTC="$toolchain/rustc" RUSTC_WRAPPER=""
export CARGO_TARGET_DIR="$output/current-native/t" CARGO_BUILD_BUILD_DIR="$output/current-native/b"
export ZIG_GLOBAL_CACHE_DIR="$output/zig" ZIG_LOCAL_CACHE_DIR="$output/zig-local"
export RUSTFLAGS="-Z threads=1 -C symbol-mangling-version=hashed -Z unstable-options"

"$toolchain/cargo" test --offline --locked --jobs 1 --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/♻️cancellation/📦️packages/🦀️rust/Cargo.toml' \
  -p semio-plugin-operation --lib cancellation_lease_tests -- --test-threads=1 \
  > "$output/codex-3d-parent-witness-unit.log" 2>&1

exec env SEMIO_NATIVE_CARGO_JOBS=1 bash "$ticket/current-native-tests.sh" 🧊️3d -Z profile-rustflags \
  --config 'profile.test.package."semio-plugin-actor-input-decoder".rustflags=["-Zno-parallel-backend"]' \
  --config 'profile.test.package."semio-s-artifact-puzzle-3d-editor".rustflags=["-Zno-parallel-backend"]' \
  -p semio-s-artifact-puzzle-3d-editor --test editor-gestures -- --nocapture --test-threads=1 \
  > "$output/codex-3d-parent-witness-gestures.log" 2>&1
