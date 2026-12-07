#!/usr/bin/env bash
set -eu
cd /home/deck/semio
root=$PWD
ticket="$root/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"
lane="$ticket/🗑️generated/claude-spr-lane"
toolchain="$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin"
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_BUILD_BUILD_DIR="$lane/b" CARGO_TARGET_DIR="$lane/t" CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTFLAGS="-Z threads=1" RUST_MIN_STACK=134217728
exec repo capacity run --memory=3000 -- "$toolchain/cargo" test --offline --locked --jobs 2 --manifest-path "$root/🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️packages/🦀️rust/Cargo.toml" --test original-command-cursor "$@" -- --test-threads=1
