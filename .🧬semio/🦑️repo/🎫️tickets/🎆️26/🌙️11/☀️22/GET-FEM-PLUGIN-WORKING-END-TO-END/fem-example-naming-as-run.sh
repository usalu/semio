#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
export CARGO_BUILD_BUILD_DIR='C:\x' CARGO_TARGET_DIR='C:\x' TMP='C:\xtmp' TEMP='C:\xtmp' TMPDIR='C:\xtmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
cd "/c/semio/✏️s/🔌️plugins/🏗️fem" && cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p semio-s-fem-app-surface --lib -- example_options > "$T/🗑️generated/ex/as.log" 2>&1
echo "rc=$?" >> "$T/🗑️generated/ex/as.log"
echo done > "$T/🗑️generated/ex/as-done"
