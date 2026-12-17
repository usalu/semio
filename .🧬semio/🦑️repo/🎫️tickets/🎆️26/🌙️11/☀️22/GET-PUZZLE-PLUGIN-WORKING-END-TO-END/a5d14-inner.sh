#!/usr/bin/env bash
# 🔧 Runs one cargo command with the shared toolchain env and writes all output to a log; stdout stays tiny. Usage: a5d14-inner.sh <log> <cargo args...>
log=$(realpath -m "$1"); shift
root=/home/deck/semio
tc=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
export CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$tc/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret"
"$tc/cargo" "$@" > "$log" 2>&1
echo "cargo exit $?" >> "$log"
tail -n 1 "$log"
