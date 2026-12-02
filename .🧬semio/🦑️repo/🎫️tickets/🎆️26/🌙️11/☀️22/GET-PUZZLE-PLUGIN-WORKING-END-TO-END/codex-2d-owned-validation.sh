#!/usr/bin/env bash
set -eu

root=$PWD
ticket="$(cd "$(dirname "$0")" && pwd)"
output="$ticket/🗑️generated"
toolchain="$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin"
manifest="$root/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.toml"
package=semio-s-artifact-puzzle-2d-text-inverse

export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER=""
check_lane="$output/current-native${SEMIO_2D_CHECK_LANE:+-$SEMIO_2D_CHECK_LANE}"
export CARGO_BUILD_BUILD_DIR="$check_lane/b" CARGO_TARGET_DIR="$check_lane/t"
export ZIG_GLOBAL_CACHE_DIR="$output/zig" ZIG_LOCAL_CACHE_DIR="$output/zig-local"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 RUST_MIN_STACK=134217728
export RUSTFLAGS="-Z threads=1 -C symbol-mangling-version=hashed -Z unstable-options"

packages=(-p "$package")
if [[ ${SEMIO_2D_CHECK_EDITOR:-0} == 1 ]]; then
  packages+=(-p semio-s-artifact-puzzle-2d-retained)
fi
"$toolchain/cargo" check --offline --locked --profile test --jobs 1 --manifest-path "$manifest" \
  "${packages[@]}" --lib > "$output/${SEMIO_2D_CHECK_LOG:-codex-2d-owned-check.log}" 2>&1

if [[ ${SEMIO_2D_CHECK_ONLY:-0} == 1 ]]; then exit 0; fi

exec bash "$ticket/current-native-tests.sh" ◻️2d -Z profile-rustflags \
  --config 'profile.test.package."semio-s-artifact-stdio-dwg-snapshot-objects-tables".rustflags=["-Zno-parallel-backend"]' \
  --config 'profile.test.package."semio-s-artifact-puzzle-2d-text-inverse".rustflags=["-Zno-parallel-backend"]' \
  -p "$package" --test owned-text -- --nocapture --test-threads=1 > "$output/codex-2d-owned-json-native.log" 2>&1
