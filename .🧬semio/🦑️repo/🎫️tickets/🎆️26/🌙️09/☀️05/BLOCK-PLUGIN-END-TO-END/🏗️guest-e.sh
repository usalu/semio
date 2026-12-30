#!/usr/bin/env bash
# 🏗️ Guest C from the frozen copy: guest-c.sh check|build. Same environment and pass arguments as native-guest.sh; no RUSTFLAGS.
F=/private/tmp/claude-501/s/068211072079/scratchpad/f; E=/private/tmp/claude-501/s/068211072079/scratchpad/evidence-e; mkdir -p $E; cd "$F" || exit 1
R=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS
export PATH=$R:$PATH SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release SEMIO_WORKSPACE_ROOT=$F CARGO_HOME=/Users/ueli/Documents/semio/.cache/b/r/m/cargo/home CARGO_BUILD_RUSTC=$R/rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_TARGET_DIR=/private/tmp/claude-501/s/068211072079/scratchpad/guest CARGO_TERM_COLOR=never CARGO_UNSTABLE_FEATURE_UNIFICATION=true CARGO_RESOLVER_FEATURE_UNIFICATION=selected
common=(--manifest-path 🌎️hub/Cargo.toml --target wasm32-wasip2 --profile release -j ${J:-4})
case $1 in
 check) args=(check "${common[@]}" --keep-going -p semio-s-artifact-block-2d-editor -p semio-s-artifact-block-3d-editor -p semio-s-artifact-block-5d-editor -p semio-hub-block);;
 build) args=(build "${common[@]}" -p semio-hub-block-component --lib);;
esac
s=$(date +%s); $R/cargo "${args[@]}" > "$E/guest-$1.log" 2>&1; x=$?; echo "$1 exit $x after $(($(date +%s)-s))s" | tee -a "$E/guest-$1.status"
grep -aE -A12 '^error' "$E/guest-$1.log" | head -40 | cut -c1-300; exit $x
