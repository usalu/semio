#!/usr/bin/env bash
# usage: dj-run.sh <label> <dir-relative-to-/c/semio> <cargo subcommand and args...>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
L="$1"; D="$2"; shift 2
cd "/c/semio/$D" || exit 2
export TMP='C:\t\djtmp' TEMP='C:\t\djtmp' TMPDIR='C:\t\djtmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\dj' CARGO_BUILD_BUILD_DIR='C:\t\dj' RUSTC_WRAPPER= RUST_MIN_STACK=134217728
G="$T/🗑️generated/dj"
SUB="$1"; shift
cargo "$SUB" -j 3 --config unstable.build-dir-new-layout=false "$@" > "$G/$L.log" 2>&1
echo "rc=$?" >> "$G/$L.log"
