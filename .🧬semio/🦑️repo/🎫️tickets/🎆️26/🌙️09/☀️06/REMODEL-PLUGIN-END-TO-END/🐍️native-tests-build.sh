#!/bin/sh
# 🧪️ Builds every Remodel native test program of the release source once; run the listed programs directly, without the compile lock.
set -u
ticket="$(cd "$(dirname "$0")" && pwd)"
tools="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
cd "$HOME/.rb/snap"
export CARGO_BUILD_RUSTC="$tools/rustc" CARGO_TARGET_DIR="$HOME/.rb/t/speed" CARGO_BUILD_BUILD_DIR="$HOME/.rb/t/speed" CARGO_UNSTABLE_FINE_GRAIN_LOCKING=false
export CARGO_BUILD_RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_DEBUG=0
set --
for name in engine dense images camera reconstruct mesh session editor-kit editor io modes; do set -- "$@" -p "semio-s-artifact-remodel-remodeling-$name"; done
/usr/bin/lockf -k "$ticket/🗑️generated/native-turn.lock" "$tools/cargo" test --release --manifest-path "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/📦️packages/🦀️rust/Cargo.toml" "$@" -p semio-s-artifact-remodel-remodeling --lib --test editor --jobs 5 --no-run > "$ticket/🗑️generated/28/tests-build.log" 2>&1
echo "exit $?" >> "$ticket/🗑️generated/28/tests-build.log"
grep -E '^error|Executable|^exit' "$ticket/🗑️generated/28/tests-build.log"
