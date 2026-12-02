#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; N=$T/🗑️generated/native-tests; G=$T/🗑️generated
while [[ ! -s $G/d1201-envelope-current-native.status ]]; do sleep 5; done
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
export PATH="/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
cd "/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🍎️tests-01/📦️packages/🦀️rust" || exit 1
repo capacity run --memory=3200 --cpu=1 -- $HOME/.cargo/bin/cargo test -j 1 --no-fail-fast --lib typed_command_full_operation_tests > $G/us-typed-current-rerun.txt 2>&1
rc=$?; echo "exit=$rc" >> $G/us-typed-current-rerun.txt; exit $rc
