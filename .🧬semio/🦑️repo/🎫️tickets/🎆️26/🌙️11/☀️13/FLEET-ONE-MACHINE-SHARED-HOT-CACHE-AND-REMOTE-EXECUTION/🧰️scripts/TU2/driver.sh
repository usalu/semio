#!/bin/zsh
# 🎟️ One proof slot, then in order: TS tests, native harness tests, native-vs-TypeScript parity, whole-repository measure. Logs under T/🗑️generated/TU2.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
G="$T/🗑️generated/TU2"
S=/Users/ueli/semio-wave-sp/1205/TU2
TC=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin
L="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
export BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_TEST_PYTHON_BINARY=/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14
cd $S/ov
echo "start $(date +%H:%M:%S)" > $G/driver.log
bun test --timeout 120000 "$L/🚧️limits/🧪️tests/🟦️.ts" "$L/🚧️limits/🧪️tests/🦀️crates/🟦️.ts" "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🧪️tests/🟦️.ts" > $G/bun-test.log 2>&1
echo "bun exit $? $(date +%H:%M:%S)" >> $G/driver.log
cd $S/harness
env PATH=$TC/bin:$PATH RUSTUP_TOOLCHAIN=nightly-2026-07-20-aarch64-apple-darwin CARGO_BUILD_RUSTC=$TC/bin/rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_TARGET_DIR=$S/target CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864 $TC/bin/cargo test --offline > $G/cargo-test.log 2>&1
echo "cargo test exit $? $(date +%H:%M:%S)" >> $G/driver.log
env PATH=$TC/bin:$PATH RUSTUP_TOOLCHAIN=nightly-2026-07-20-aarch64-apple-darwin CARGO_BUILD_RUSTC=$TC/bin/rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_TARGET_DIR=$S/target CARGO_INCREMENTAL=0 $TC/bin/cargo build --offline > $G/cargo-build.log 2>&1
echo "cargo build exit $? $(date +%H:%M:%S)" >> $G/driver.log
cd $S/ov
bun run $T/🧰️scripts/TU2/parity.ts $S/harness/../target/debug/tu2-native-harness > $G/parity.log 2>&1
echo "parity exit $? $(date +%H:%M:%S)" >> $G/driver.log
bun run $T/🧰️scripts/TU2/measure.ts /Users/ueli/Documents/semio $G/measure.jsonl > $G/measure.log 2>&1
echo "exit $?" >> $G/measure.log
echo "measure done $(date +%H:%M:%S)" >> $G/driver.log
