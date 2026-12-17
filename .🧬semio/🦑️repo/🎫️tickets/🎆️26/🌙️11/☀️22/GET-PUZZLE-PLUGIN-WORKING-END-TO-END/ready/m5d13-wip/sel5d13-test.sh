#!/usr/bin/env bash
# Runs the sel5d13 package tests under a 2500 MB grant. Usage: sel5d13-test.sh <log> <package dir> [cargo test args]
set -u
log=$(realpath -m "$1"); package=$(realpath -m "$2"); shift 2
root=/home/deck/semio
tc=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret"
cd "$root"
repo capacity run --memory=2500 -- "$tc/cargo" test --offline --jobs 2 --features testkit --manifest-path "$package/Cargo.toml" "$@" > "$log" 2>&1
echo "test exit $?" >> "$log"
