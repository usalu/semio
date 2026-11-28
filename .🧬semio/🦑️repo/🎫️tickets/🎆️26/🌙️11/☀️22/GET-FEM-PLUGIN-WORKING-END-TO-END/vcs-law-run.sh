#!/usr/bin/env bash
# Runs a vcs test target natively in private dirs. Usage: vcs-law-run.sh <tag> <lib|tests|check-lib|check-tests> [test filter...]
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/vt"; mkdir -p "$G" /c/t/vttmp
export TMP='C:\t\vttmp' TEMP='C:\t\vttmp' TMPDIR='C:\t\vttmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
export CARGO_UNSTABLE_BUILD_DIR_NEW_LAYOUT=false CARGO_UNSTABLE_FINE_GRAIN_LOCKING=false CARGO_TARGET_DIR='C:\t\vt' CARGO_BUILD_BUILD_DIR='C:\t\vt'
TAG="$1"; MODE="$2"; shift 2
V="/c/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🌿️vcs"
C=(-j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""')
case "$MODE" in
 lib) cd "$V/📦️packages/🦀️rust" && cargo test "${C[@]}" -p semio-os-vcs --lib --no-fail-fast -- "$@" ;;
 tests) cd "$V/🧪️tests/🥣️companion/📦️packages/🦀️rust" && cargo test "${C[@]}" -p semio-os-vcs-tests --no-fail-fast -- "$@" ;;
 check-lib) cd "$V/📦️packages/🦀️rust" && cargo test "${C[@]}" -p semio-os-vcs --lib --no-run --message-format short ;;
 check-tests) cd "$V/🧪️tests/🥣️companion/📦️packages/🦀️rust" && cargo test "${C[@]}" -p semio-os-vcs-tests --no-run --message-format short ;;
esac > "$G/$TAG.log" 2>&1
echo "rc=$?" >> "$G/$TAG.log"
