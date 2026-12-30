#!/bin/bash
# 🦀️ Compile set in ab58's own copy (prepare.py) and target clone. No argument: `cargo metadata --locked --offline`, compiles nothing. --compile: only once the coordinator has written "SLOT YOURS".
set -eu
S=/private/tmp/claude-501/s/021920679700/scratchpad
B="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
export CARGO_HOME="$S/cargo-home" RUSTUP_HOME="$HOME/.rustup" RUSTUP_AUTO_INSTALL=0 CARGO_NET_OFFLINE=true PATH="$B:$PATH" RUSTC="$B/rustc" RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR="$S/quiet/native-ab58" CARGO_BUILD_BUILD_DIR="$S/quiet/native-ab58/b"
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_PROFILE_TEST_DEBUG
if [ ! -d "$CARGO_TARGET_DIR" ]; then
  [ "${1:-}" = --compile ] || { echo "no target clone yet: run with --compile after SLOT YOURS" >&2; exit 3; }
  (cd "$S/quiet" && cp -c -R native-repairs-2 native-ab58) || { echo "clone failed: tell the coordinator" >&2; exit 4; }
  rm -rf "$S"/quiet/native-ab58/b/debug/build/semio-*
fi
[ -d "$S/ab58-types/compile" ] || python3 -I "$(cd "$(dirname "$0")" && pwd)/prepare.py" "$S/ab58-types/compile"
cd "$S/ab58-types/compile"
# Only the crates the patches touch. --compile builds the test programs, --test runs them.
SET=(); for name in capacity-estimates capacity-run-admission holder-census image-detach repo-cache-gc-reader repo-cache-status repo-cargo-unit-hashes repo-fleet-status repo-fleet-status-reader-build-state; do SET+=(-p "semio-framework-$name"); done
case "${1:-}" in
"") "$B/cargo" metadata --format-version 1 --locked --offline >/dev/null && echo "resolves: locked and offline" ;;
--compile) exec "$B/cargo" test --no-run --no-fail-fast --locked --offline --jobs "${JOBS:-2}" "${SET[@]}" ;;
--test) mkdir -p "$S/ab58-types/tmp" "$S/ab58-types/hostcap"; export TMPDIR="$S/ab58-types/tmp" SEMIO_HOST_CAPACITY_DIRECTORY="$S/ab58-types/hostcap"; exec "$B/cargo" test --no-fail-fast --locked --offline --jobs "${JOBS:-2}" -p semio-framework-capacity-estimates -- --test-threads=2 ;;
--oracle) export TMPDIR="$S/ab58-types/tmp" SEMIO_HOST_CAPACITY_DIRECTORY="$S/ab58-types/hostcap"; mkdir -p "$TMPDIR" "$SEMIO_HOST_CAPACITY_DIRECTORY"; exec "$B/cargo" test --locked --offline --jobs "${JOBS:-2}" -p semio-framework-repo-doctor --test oracle ;;
--rest) mkdir -p "$S/ab58-types/tmp" "$S/ab58-types/hostcap"; export TMPDIR="$S/ab58-types/tmp" SEMIO_HOST_CAPACITY_DIRECTORY="$S/ab58-types/hostcap"; r=0
  [ -n "${NAMES:-}" ] || { "$B/cargo" test --locked --offline --jobs 1 -p semio-framework-repo-doctor --test oracle || r=1; echo "STEP doctor-oracle done"; }
  for name in ${NAMES:-capacity-estimates capacity-decision repo-cargo-unit-hashes}; do "$B/cargo" test --no-fail-fast --locked --offline --jobs 1 -p "semio-framework-$name" -- --test-threads=2 || r=1; echo "STEP $name done"; done; exit $r ;;
*) echo "usage: compile.sh [--compile|--test|--oracle]" >&2; exit 2 ;;
esac
