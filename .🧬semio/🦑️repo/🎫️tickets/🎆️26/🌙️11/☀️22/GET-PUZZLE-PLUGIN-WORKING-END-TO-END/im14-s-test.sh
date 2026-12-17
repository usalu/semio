#!/usr/bin/env bash
# 🔎 Runs cargo in the scratch framework copy (🗑️generated/s14, pack tree copied, the rest linked) in the fast lane. Usage: im14-s-test.sh <log> <cargo subcommand and args>
root=/home/deck/semio; toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
here=$(cd "$(dirname "$0")" && pwd); log=$here/$1; shift; cd "$here/🗑️generated/s15" || exit 1
CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret" CARGO_BUILD_BUILD_DIR="$root/.cache/s/ret/b14" repo capacity run --memory=2000 -- "$toolchain/cargo" "$1" --offline --jobs 2 "${@:2}" > "$log" 2>&1
