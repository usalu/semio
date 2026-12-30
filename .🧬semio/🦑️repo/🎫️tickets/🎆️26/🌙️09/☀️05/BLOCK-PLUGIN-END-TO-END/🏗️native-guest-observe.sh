#!/usr/bin/env bash
# 🔭️ Records what the finished native guest build of `🏗️native-guest.sh` compiled: the same build again (every unit fresh) with Cargo's JSON messages, its unit graph and the start time, for `🏗️browser-module.ts`. Run only after the guest build succeeded; same environment, so nothing is rebuilt.
T=$(cd "$(dirname "$0")" && pwd); F=/private/tmp/claude-501/s/068211072079/scratchpad/f; cd "$F" || exit 1; R=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS
export PATH=$R:$PATH SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release SEMIO_WORKSPACE_ROOT=$F CARGO_HOME=/Users/ueli/Documents/semio/.cache/b/r/m/cargo/home CARGO_BUILD_RUSTC=$R/rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_TARGET_DIR=/private/tmp/claude-501/s/068211072079/scratchpad/guest CARGO_TERM_COLOR=never CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected
G="${G:-$T/🗑️generated}"; mkdir -p "$G"
args=(build --manifest-path 🌎️hub/Cargo.toml -p semio-hub-block-component --lib --target wasm32-wasip2 --profile release)
$R/cargo "${args[@]}" -Z unstable-options --unit-graph > "$G/guest-unit-graph.json" 2> "$G/guest-observe.log" || { echo "unit graph failed"; tail -5 "$G/guest-observe.log"; exit 1; }
echo $(($(date +%s) * 1000)) > "$G/guest-observed-at.txt"
$R/cargo "${args[@]}" --message-format=json > "$G/guest-messages.jsonl" 2>> "$G/guest-observe.log" || { echo "observation build failed"; tail -5 "$G/guest-observe.log"; exit 1; }
echo "observed $(grep -c '"reason":"compiler-artifact"' "$G/guest-messages.jsonl") units, $(grep -c '"fresh":false' "$G/guest-messages.jsonl") rebuilt"
