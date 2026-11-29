#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
export CARGO_TARGET_DIR='C:\t\fault29' TMP='C:\t\fault29tmp' TEMP='C:\t\fault29tmp' TMPDIR='C:\t\fault29tmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
unset CARGO_BUILD_BUILD_DIR
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"
cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p semio-s-artifact-fem-3d-editor --test editor_app -- the_space_chord > "$T/🗑️generated/resfault/law3-3d.log" 2>&1
echo "rc=$?" >> "$T/🗑️generated/resfault/law3-3d.log"
echo done > "$T/🗑️generated/resfault/law3-done.txt"
