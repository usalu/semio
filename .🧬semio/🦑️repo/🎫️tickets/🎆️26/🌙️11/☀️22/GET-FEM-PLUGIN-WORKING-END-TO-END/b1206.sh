#!/usr/bin/env bash
# usage: b1206.sh <2d|3d> ; builds all test exes of the editor package natively (3d lane fn3, 2d lane fn4)
dim=$1; shift
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/native-1206"
if [ $dim = 2d ]; then lane=fn4; A="◻️2d"; else lane=fn3; A="🧊️3d"; fi
D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/$A/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust"
mkdir -p /c/t/tmp1206; cd "$D" || exit 2
export CARGO_TARGET_DIR="C:/t/$lane" CARGO_BUILD_BUILD_DIR="C:/t/$lane" TMP="C:/t/tmp1206" TEMP="C:/t/tmp1206" TMPDIR="C:/t/tmp1206"
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 RUSTC_WRAPPER= CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
for i in 1 2 3; do
cargo test --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --offline -j 5 --no-run "$@" > "$G/build-$dim.log" 2>&1; c=$?
[ $c = 0 ] && break; grep -q "STATUS_\|rustc.*crash\|internal compiler\|E0786" "$G/build-$dim.log" || break; done
echo "EXIT $c" >> "$G/build-$dim.log"
