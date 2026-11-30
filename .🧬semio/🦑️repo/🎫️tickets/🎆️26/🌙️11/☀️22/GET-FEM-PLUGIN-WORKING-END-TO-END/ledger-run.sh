#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/ledger"; mkdir -p "$G" /c/t/ledger/tmp
export CARGO_TARGET_DIR='C:\t\ledger' CARGO_BUILD_BUILD_DIR='C:\t\ledgerb' TMP='C:\t\ledger\tmp' TEMP='C:\t\ledger\tmp' CARGO_INCREMENTAL=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
A="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
case "$2" in 2d) DIR="$A/◻️2d";; 3d) DIR="$A/🧊️3d";; *) DIR="$2";; esac
LOG="$G/$1.log"; PKG="$3"; shift 3
(cd "$DIR" && cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config profile.dev.debug=0 --config profile.test.debug=0 -p "$PKG" "$@") > "$LOG" 2>&1
echo "rc=$?" >> "$LOG"
