#!/bin/bash
export CARGO_TARGET_DIR='C:\t\dg' CARGO_BUILD_BUILD_DIR='C:\t\dg' RUST_MIN_STACK=134217728 CARGO_INCREMENTAL=0
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/${1:-◻️2d}" || exit 1
shift
cargo check -j 2 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' "$@" > "$T/🗑️generated/dg/check.log" 2>&1
echo "rc=$?" >> "$T/🗑️generated/dg/check.log"
