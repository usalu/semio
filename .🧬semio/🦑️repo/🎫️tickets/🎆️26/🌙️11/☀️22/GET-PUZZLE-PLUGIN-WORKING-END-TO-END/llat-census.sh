#!/usr/bin/env bash
set -eu
D="/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END/🗑️generated"
root=/home/deck/semio
toolchain="$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin"
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" ZIG_GLOBAL_CACHE_DIR="$D/zig" ZIG_LOCAL_CACHE_DIR="$D/zig-local"
export RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_BUILD_BUILD_DIR="$D/current-native-3d/b" CARGO_TARGET_DIR="$D/current-native-3d/t"
export RUST_MIN_STACK=134217728 CARGO_PROFILE_TEST_STRIP=none CARGO_PROFILE_DEV_STRIP=none
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 RUSTFLAGS="-Z threads=1"
cd "$root"
exec "$toolchain/cargo" test --offline -j2 -p semio-os-store-original-batch-abort-tests --lib one_mutation_original_batch_publication_phase_census -- --nocapture --test-threads=1
