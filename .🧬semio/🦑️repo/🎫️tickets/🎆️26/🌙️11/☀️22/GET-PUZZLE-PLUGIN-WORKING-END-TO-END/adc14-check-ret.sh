#!/usr/bin/env bash
# 🔎 Runs one cargo check of a crate in the separate ret build folder, outside the nat flock, always --locked, retrying a capacity retry (exit 75) up to 6 times. Usage: adc14-test-ret.sh <log> <memory-mb> <cargo check args...>
set -u
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(git -C "$ticket" rev-parse --show-toplevel)
cd "$root"
log=$1 memory=$2; shift 2
toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
for attempt in $(seq 1 40); do
  CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret" CARGO_BUILD_BUILD_DIR="$root/.cache/s/ret/b" \
    repo capacity run --memory="$memory" -- "$toolchain/cargo" check --offline --locked --jobs 2 "$@" > "$log" 2>&1
  code=$?
  [ "$code" -ne 75 ] && break; sleep 45
done
echo "exit $code" >> "$log"
