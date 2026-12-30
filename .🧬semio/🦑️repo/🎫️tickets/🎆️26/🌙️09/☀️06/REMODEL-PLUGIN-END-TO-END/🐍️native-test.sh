#!/bin/sh
# Shared native test run of the remodel workspace with one target folder and one set of flags for every agent.
# usage: 🐍️native-test.sh <package> [test args...]    (REMODEL_SOURCE selects the tree, default ~/.rb/rc-bdc1; TARGET_ARGS selects targets, default --lib)
T=$(cd "$(dirname "$0")" && pwd)
package=$1
shift
cd "${REMODEL_SOURCE:-$HOME/.rb/rc-bdc1}" || exit 1
rustc=$(rustup which rustc) || exit 1
mkdir -p "$T/🗑️generated"
CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_BUILD_RUSTC=$rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_UNSTABLE_FINE_GRAIN_LOCKING=false CARGO_TARGET_DIR="$HOME/.rb/t/speed" CARGO_BUILD_BUILD_DIR="$HOME/.rb/t/speed" \
  exec /usr/bin/lockf -k "$T/🗑️generated/native-turn.lock" cargo test --release --manifest-path "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/Cargo.toml" -p "$package" ${TARGET_ARGS:---lib} -- "$@"
