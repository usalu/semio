#!/bin/sh
# 📞️ The actor-input laws over a source clone with a build folder of their own, one job, beside the queued build: sh loop-cargo.sh [test name filters]
cd /Users/ueli/Documents/semio || exit 1
C="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
export PATH="$C:$PATH" RUSTC="$C/rustc" RUSTC_WRAPPER= CARGO_BUILD_RUSTC="$C/rustc" CARGO_BUILD_RUSTC_WRAPPER=
export CARGO_HOME="$PWD/.cache/native-mcp/home" CARGO_TARGET_DIR="$PWD/.cache/native-mcp/loop-t" CARGO_BUILD_BUILD_DIR="$PWD/.cache/native-mcp/loop-b" CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 SEMIO_LANGUAGE=en RUST_MIN_STACK=67108864
src="$PWD/.cache/native-mcp/loop-src"
manifest="$(cd "$src" && grep -rl --include=Cargo.toml '^name = "semio-plugin-actor-input"' 🧰️framework | head -1)"
exec repo capacity run --memory=1536 --cpu=1 -- "$C/cargo" -Zunstable-options -C "$src" test --offline --jobs 1 --manifest-path "$manifest" -- --nocapture --test-threads=1 "$@"
