#!/usr/bin/env bash
# 🧪 Runs one cargo check of the m3d13 copy package in the second target folder, outside the nat flock. Usage: m3d13-check.sh <log> <memory-mb> <cargo args...>
set -u
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$ticket" rev-parse --show-toplevel)
cd "$root"
log=$1 memory=$2; shift 2
toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret" CARGO_BUILD_BUILD_DIR="$root/.cache/s/ret/b" \
  repo capacity run --memory="$memory" -- "$toolchain/cargo" check --offline --locked --manifest-path "$ticket/🗑️generated/m3d13-pkg2/Cargo.toml" --features testing --jobs 2 "$@" > "$log" 2>&1
echo "exit $?" >> "$log"
