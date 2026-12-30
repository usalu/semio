#!/bin/bash
# 🦀️ usage: s26-cargo.sh <log name> <cargo args…> (WORKSPACE, JOBS optional). `native-cargo.sh` for the private build tree S26.
set -uo pipefail
root=/Users/ueli/t/s26
bin=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
log="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/SOURCING-TYPOLOGY-PRODUCTION/🗑️generated/$1.log"; shift
cd "${WORKSPACE:-$root/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation}" || exit 1
bun=$(ls -t $HOME/Library/Caches/semio/runtimes/bun/*/bun | head -1)
export PATH="$HOME/t/sourcing/shim:$bin:$(dirname "$bun"):$PATH" RUSTC="$bin/rustc" RUSTC_WRAPPER="" CARGO_BUILD_RUSTC_WRAPPER="" CARGO_TARGET_DIR=$HOME/t/sourcing CARGO_BUILD_BUILD_DIR=$HOME/t/sourcing/build
export CARGO_HOME="$HOME/t/s26-cargo"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_BUILD_JOBS=${JOBS:-2} SEMIO_LANGUAGE=en CARGO_TERM_COLOR=never
taskpolicy -c utility nice -n 10 "$bin/cargo" "$@" > "$log" 2>&1
code=$?; echo "EXIT $code" >> "$log"
echo "CARGO EXIT $code"; grep -E "^error" "$log" | sort | uniq -c | sort -rn | head -40; grep -E "^test .*FAILED|^test result: FAILED" "$log" | head -60
exit $code
