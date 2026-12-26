#!/bin/sh
# 🚪️ The component laws of the interpreter runtime over codec-src: build the test program in the night folders, then run it directly, one test at a time.
cd /Users/ueli/Documents/semio || exit 1
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE*)"; N="$PWD/.cache/native-mcp"; L="$T/🗑️generated/measure/codec-open-build.log"
NATIVE_FIRST=1 NATIVE_NEXT=1 NATIVE_SOURCE="$N/codec-src" sh "$T/native-cargo.sh" test --no-run --offline --config "build.build-dir=\"$N/b/night\"" --target-dir "$N/t/night" -p semio-plugin-interpreter-runtime --lib > "$L" 2>&1 || { echo "build failed"; grep -a "^error" "$L" | head -5; exit 1; }
B="$(sed -n 's/.*Executable unittests [^(]*(\(.*\))$/\1/p' "$L" | tail -1)"; echo "program: $B"
export RUST_MIN_STACK=67108864 CARGO_HOME="$N/home" SEMIO_TEST_ARTIFACT_DIR="$N/test-artifacts" CARGO_TARGET_DIR="$N/t/night" CARGO_BUILD_BUILD_DIR="$N/b/night" PATH="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin:$PATH"
C="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"; export RUSTC="$C/rustc" CARGO="$C/cargo" RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$C/rustc" CARGO_BUILD_RUSTC_WRAPPER= SEMIO_LANGUAGE=en CARGO_INCREMENTAL=0
export CARGO_MANIFEST_DIR="$N/codec-src/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter/🏃️runtime/📦️packages/🦀️rust"
repo capacity run --memory=${CODEC_MEMORY:-3072} --cpu=2 -- sh -c 'cd "$CARGO_MANIFEST_DIR" && exec "$0" "$1" --test-threads=1' "$B" "${1:-owned_instance_open_tests}" > "$T/🗑️generated/measure/codec-open-run.log" 2>&1; code=$?
grep -a "^test \|test result\|panicked\|^  left\|^ right\|ended with" "$T/🗑️generated/measure/codec-open-run.log" | cut -c1-300; echo "exit $code"
