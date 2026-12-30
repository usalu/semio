#!/usr/bin/env bash
# 🧩️ Builds the release wasm32-wasip2 Block guest from the frozen copy with the canonical pass arguments; no RUSTFLAGS, so .cargo/config.toml applies.
T=$(cd "$(dirname "$0")" && pwd); F=/private/tmp/claude-501/s/068211072079/scratchpad/f; cd "$F"; R=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS
export PATH=$R:$PATH SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release SEMIO_WORKSPACE_ROOT=$F CARGO_HOME=/Users/ueli/Documents/semio/.cache/b/r/m/cargo/home CARGO_BUILD_RUSTC=$R/rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_TARGET_DIR=/private/tmp/claude-501/s/068211072079/scratchpad/guest CARGO_TERM_COLOR=never CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected
s=$(date +%s); $R/cargo build --manifest-path 🌎️hub/Cargo.toml -p semio-hub-block-component --lib --target wasm32-wasip2 --profile release -j ${J:-6} > "$T/🗑️generated/guest-cargo.log" 2>&1; x=$?; echo "guest exit $x after $(($(date +%s)-s))s"; grep -aE '^error' "$T/🗑️generated/guest-cargo.log" | head; tail -3 "$T/🗑️generated/guest-cargo.log" | cut -c1-200
