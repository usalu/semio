#!/usr/bin/env bash
# usage: LABEL=x bq-test.sh <package> [dir-under-artifacts or ROOT] -- cargo test args after
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
P="$1"; D="$2"; shift 2
if [ "$D" = ROOT ]; then cd /c/semio || exit 2; else cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/$D" || exit 2; fi
export TMP='C:\t\bqtmp' TEMP='C:\t\bqtmp' TMPDIR='C:\t\bqtmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\bq' CARGO_BUILD_BUILD_DIR='C:\t\bq' RUSTC_WRAPPER= RUST_MIN_STACK=134217728
G="$T/🗑️generated/bq"
cargo test -j 4 --config unstable.build-dir-new-layout=false --config profile.dev.debug=0 --config profile.test.debug=0 -p "$P" "$@" > "$G/$LABEL.log" 2>&1
echo "rc=$?" >> "$G/$LABEL.log"
