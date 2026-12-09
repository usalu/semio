#!/usr/bin/env bash
# usage: [EXTRA="filter args"] fc-run.sh <2d|3d> <name> <cargo args...>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
case "$1" in 2d) D="◻️2d";; 3d) D="🧊️3d";; esac; shift
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/$D" || exit 2
export CARGO_UNSTABLE_BUILD_DIR_NEW_LAYOUT=false CARGO_UNSTABLE_FINE_GRAIN_LOCKING=false
export TMP='C:\t\fctmp' TEMP='C:\t\fctmp' TMPDIR='C:\t\fctmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_TARGET_DIR='C:\t\fc' CARGO_BUILD_BUILD_DIR='C:\t\fcb'
N="$1"; shift
cargo --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' "$@" -j 3 --message-format short -- $EXTRA > "$T/🗑️generated/fc-$N.log" 2>&1
echo "rc=$?" >> "$T/🗑️generated/fc-$N.log"
