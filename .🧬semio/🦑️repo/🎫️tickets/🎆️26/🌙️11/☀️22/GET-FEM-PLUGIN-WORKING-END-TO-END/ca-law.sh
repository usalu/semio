#!/usr/bin/env bash
# 🧠️ Runs one law natively in the private ca lane. Usage: ca-law.sh <tag> <dir:2d|3d> <pkg> <--lib|--test name> <filter>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/ca"; mkdir -p "$G" /c/t/catmp
export CARGO_TARGET_DIR='C:\t\ca' CARGO_BUILD_BUILD_DIR='C:\t\ca' TMP='C:\t\catmp' TEMP='C:\t\catmp' TMPDIR='C:\t\catmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
A="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
case "$2" in 2d) DIR="$A/◻️2d";; 3d) DIR="$A/🧊️3d";; *) DIR="$2";; esac
LOG="$G/$1.log"
PKG="$3"; shift 3
(cd "$DIR" && cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' -p "$PKG" "$@") > "$LOG" 2>&1
echo "rc=$?" >> "$LOG"
