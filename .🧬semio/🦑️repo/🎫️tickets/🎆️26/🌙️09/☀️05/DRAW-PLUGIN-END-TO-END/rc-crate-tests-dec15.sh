#!/bin/sh
# 🧪️ Runs the retained-clone crates' cargo tests in the framework workspace under a capacity grant; usage: rc-crate-tests-dec15.sh <memory-mb> <log-name> <cargo-test-args...>
R="$(cd "$(dirname "$0")/../../../../../../.." && pwd)"
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
G="$T/🗑️generated"
TC="$(dirname "$(rustup which rustc)")"
cd "$R/🧰️framework" || exit 1
mem="$1"; log="$2"; shift 2
SEMIO_LANGUAGE=en repo capacity run --memory="$mem" --cpu=2 --jobs=2 -- env RUSTC=$TC/rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_BUILD_RUSTC=$TC/rustc CARGO_TARGET_DIR=$G/rc-target CARGO_BUILD_BUILD_DIR=$G/rc-build CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 SEMIO_LANGUAGE=en $TC/cargo test --no-fail-fast -j 2 "$@" > "$G/$log.txt" 2>&1
echo "exit $?" >> "$G/$log.txt"
