#!/bin/zsh
# usage: harness.sh <cargo args...>   runs cargo in the harness crate under a proof slot, waiting for the measure run first
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
TC=$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin
log=$1; shift
while ! /usr/bin/grep -q "^exit" $T/🗑️generated/TU2/measure.log 2>/dev/null; do /bin/sleep 20; done
cd /Users/ueli/semio-wave-sp/1205/TU2/harness && env PATH=$TC/bin:$PATH RUSTUP_TOOLCHAIN=nightly-2026-07-20-aarch64-apple-darwin CARGO_BUILD_RUSTC=$TC/bin/rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/semio-wave-sp/1205/TU2/target CARGO_INCREMENTAL=0 RUST_MIN_STACK=67108864 $T/🧰️scripts/proof-slot.sh TU2 $TC/bin/cargo "$@" > $T/🗑️generated/TU2/$log 2>&1
echo "exit $?" >> $T/🗑️generated/TU2/$log
