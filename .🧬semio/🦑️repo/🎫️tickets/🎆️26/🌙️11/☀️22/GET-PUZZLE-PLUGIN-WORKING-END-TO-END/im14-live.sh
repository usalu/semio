#!/usr/bin/env bash
# 🔎 Live checks of the landed pack fix in the fast lane: pack-record and pack-format suites, then the store crate's lib check.
here=$(cd "$(dirname "$0")" && pwd); cd /home/deck/semio || exit 1; g=$here/🗑️generated
root=/home/deck/semio; toolchain=$root/.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin
run(){ log=$1; shift; CARGO_HOME="$root/.cache/b/r/m/cargo/home" RUSTC="$toolchain/rustc" RUSTC_WRAPPER="" CARGO_TARGET_DIR="$root/.cache/s/ret" CARGO_BUILD_BUILD_DIR="$root/.cache/s/ret/b" repo capacity run --memory=2000 -- "$toolchain/cargo" "$@" > "$log" 2>&1; echo "$log exit $?" >> "$g/live-summary.log"; }
run "$g/live-1.log" test --offline --locked --jobs 2 --manifest-path /home/deck/semio/🧰️framework/Cargo.toml -p semio-framework-pack-record -p semio-framework-pack-format
run "$g/live-2.log" check --offline --locked --jobs 2 --manifest-path /home/deck/semio/🧰️framework/Cargo.toml -p "$1" --lib
echo finished >> "$g/live-summary.log"
