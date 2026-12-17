#!/usr/bin/env bash
# 🔎 Type-checks the generated 2D mutation package with its tests under a 2000 MB capacity grant. Usage: m2d12-check.sh <log> <package dir>
set -u
log=$(realpath -m "$1")
package=$(realpath -m "$2")
[ -f "$package/Cargo.toml" ] || { echo "check exit 66: no package at $package" | tee "$log"; exit 66; }
root=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
tc=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret"
cd "$root"
repo capacity run --memory=2000 -- "$tc/cargo" check --offline --locked --jobs 2 --tests --features testkit --manifest-path "$package/Cargo.toml" > "$log" 2>&1
echo "check exit $?" >> "$log"
