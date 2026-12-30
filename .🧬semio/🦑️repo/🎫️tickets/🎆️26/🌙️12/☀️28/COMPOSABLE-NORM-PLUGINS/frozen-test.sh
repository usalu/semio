#!/bin/sh
# frozen-test.sh <cargo args…>: runs cargo over the six norm plugins of ~/norm-frozen; PLUGINS narrows them. Start it through booked.sh.
tc=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin; o=$HOME/norm-proof
bun=$(dirname "$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)")
export CARGO_HOME=$o/cargo-home PATH="$tc:$HOME/.cargo/bin:$bun:$PATH" RUSTC=$tc/rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC=$tc/rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_NET_OFFLINE=true CARGO_BUILD_BUILD_DIR=$o/b/build CARGO_INCREMENTAL=0 SEMIO_BUILD_MODE=prototype CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off RUST_MIN_STACK=67108864 SEMIO_WORKSPACE_ROOT=$HOME/norm-frozen
cd "$HOME/norm-frozen/🌎️hub" || exit 2; sub=$1; shift
P=""; for x in ${PLUGINS:-energy product-data eurocode eurocode-ground eurocode-structural eurocode-materials}; do P="$P -p semio-hub-norm-$x"; done
exec "$tc/cargo" "$sub" --locked -j "${JOBS:-3}" --target-dir "$o/b/target" $P "$@"
