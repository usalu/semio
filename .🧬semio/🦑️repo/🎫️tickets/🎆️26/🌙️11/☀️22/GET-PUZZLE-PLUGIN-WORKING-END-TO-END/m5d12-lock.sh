#!/usr/bin/env bash
# 🔒 Refreshes the generated 5D mutation package's lock offline.
set -u
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
tc=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret"
cd "$root"
repo capacity run --memory=600 -- "$tc/cargo" update --workspace --offline --manifest-path "$1/Cargo.toml" 2>&1 | grep -v '^\[capacity\]' | cut -c1-200 | tail -25
echo "lock done $?"
