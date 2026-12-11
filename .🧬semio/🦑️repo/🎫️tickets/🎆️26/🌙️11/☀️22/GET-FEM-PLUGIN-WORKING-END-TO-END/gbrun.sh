#!/usr/bin/env bash
# usage: gbrun.sh <2d|3d> <logname> <cargo test args...>   (native, single lane C:\t\gb)
dim=$1; log=$2; shift 2
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/gb"; mkdir -p "$G" /c/t/gbtmp
if [ $dim = 2d ]; then A="fem/🗿️artifacts/◻️2d"; elif [ $dim = root ]; then A=""; else A="fem/🗿️artifacts/🧊️3d"; fi
if [ $dim = root ]; then cd "/c/semio/🧰️framework" || exit 2; else cd "/c/semio/✏️s/🔌️plugins/🏗️$A" || exit 2; fi
export CARGO_TARGET_DIR='C:\t\gb' CARGO_BUILD_BUILD_DIR='C:\t\gb' TMP='C:\t\gbtmp' TEMP='C:\t\gbtmp' TMPDIR='C:\t\gbtmp' CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 RUSTC_WRAPPER= CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config 'unstable.build-dir-new-layout=false' "$@" > "$G/$log.log" 2>&1
echo "EXIT $?" >> "$G/$log.log"
