#!/usr/bin/env bash
# 🛂️ Builds the native descriptor emitter from the frozen copy.
T=$(cd "$(dirname "$0")" && pwd); F=/private/tmp/claude-501/s/068211072079/scratchpad/f; cd "$F"; R=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS
export PATH=$R:$PATH SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release SEMIO_WORKSPACE_ROOT=$F CARGO_HOME=/Users/ueli/Documents/semio/.cache/b/r/m/cargo/home CARGO_BUILD_RUSTC=$R/rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_TARGET_DIR=/private/tmp/claude-501/s/068211072079/scratchpad/emitter CARGO_TERM_COLOR=never CARGO_PROFILE_RELEASE_DEBUG=0
s=$(date +%s); $R/cargo build --manifest-path Cargo.toml -p semio-plugin-describe --release -j ${J:-4} > "$T/🗑️generated/emitter-cargo.log" 2>&1; x=$?; echo "emitter exit $x after $(($(date +%s)-s))s"; grep -aE -A8 '^error' "$T/🗑️generated/emitter-cargo.log" | head -20; tail -2 "$T/🗑️generated/emitter-cargo.log" | cut -c1-200; ls -l /private/tmp/claude-501/s/068211072079/scratchpad/emitter/release/semio-plugin-describe
