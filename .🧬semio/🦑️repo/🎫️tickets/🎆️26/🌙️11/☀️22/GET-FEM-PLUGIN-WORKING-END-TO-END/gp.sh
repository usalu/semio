#!/usr/bin/env bash
# usage: gp.sh <2d|3d> <logname> <cargo test args...>   (gesture-preview speed lane, -j 2 hard cap)
dim=$1; log=$2; shift 2
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/gp"; mkdir -p "$G" /c/t/gptmp
if [ $dim = 2d ]; then A="◻️2d"; else A="🧊️3d"; fi
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/$A/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust" || exit 2
export CARGO_TARGET_DIR='C:\t\gp' CARGO_BUILD_BUILD_DIR='C:\t\gpb' TMP='C:\t\gptmp' TEMP='C:\t\gptmp' TMPDIR='C:\t\gptmp' CARGO_INCREMENTAL=0
export RUST_MIN_STACK=134217728 RUSTC_WRAPPER= CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
for i in 1 2 3 4 5 6 7 8 9 10; do
cargo test --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --offline -j 2 "$@" > "$G/$log.log" 2>&1; c=$?
[ $c = 0 ] && break; grep -q "^error\[E\|^error: could not compile" "$G/$log.log" || break; sleep 120; done
echo "EXIT $c" >> "$G/$log.log"
