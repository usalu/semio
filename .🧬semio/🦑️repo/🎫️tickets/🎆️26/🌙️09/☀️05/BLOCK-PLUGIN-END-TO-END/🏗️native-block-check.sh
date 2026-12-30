#!/usr/bin/env bash
# usage: native-block-check.sh <name> <workspace folder> <cargo args...>
# 🏗️ Native cargo without the capacity gate; own target folder under the scratchpad.
F=/private/tmp/claude-501/s/068211072079/scratchpad/f; cd "$F"; export SEMIO_WORKSPACE_ROOT="$F"; S=/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane; R=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin; n=$1; m=$2; c=$3; shift 3
export PATH=$R:$PATH SEMIO_LANGUAGE=en CARGO_HOME=/Users/ueli/Documents/semio/.cache/b/r/m/cargo/home CARGO_BUILD_RUSTC=$R/rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_BUILD_TARGET_DIR=$S/t CARGO_BUILD_BUILD_DIR=$S/b CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_TERM_COLOR=never
T="${OUT:-/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/🗑️generated}"
s0=$(date +%s); $R/cargo $c --manifest-path "$m/Cargo.toml" -j ${J:-4} "$@" > "$T/native-$n.log" 2>&1; s=$?
echo "native $n exit $s after $(($(date +%s)-s0))s"; LC_ALL=C grep -aE '^error|test result|FAILED|panicked' "$T/native-$n.log" | sort | uniq -c | sort -nr | head -40 | cut -c1-260; tail -3 "$T/native-$n.log" | cut -c1-300
