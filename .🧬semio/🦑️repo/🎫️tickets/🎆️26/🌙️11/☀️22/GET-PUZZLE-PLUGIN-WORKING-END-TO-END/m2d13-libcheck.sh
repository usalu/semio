#!/usr/bin/env bash
# 🔎 Checks one crate lib without testkit. Usage: m2d13-libcheck.sh <log> <crate dir>
set -u
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
tc=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret"
cd "$root"
repo capacity run --memory=2500 -- "$tc/cargo" check --lib --offline --jobs 2 --manifest-path "$2/Cargo.toml" > "$1" 2>&1
echo "check exit $?" >> "$1"
