#!/usr/bin/env bash
# usage: stall-1206b-test.sh <2d|3d> <test target> <filter...>
dim=$1; tgt=$2; shift 2
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/stall-1206b"
if [ $dim = 2d ]; then A="◻️2d"; else A="🧊️3d"; fi
D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/$A/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust"
mkdir -p /c/t/stbtmp; cd "$D" || exit 2
export CARGO_TARGET_DIR="C:/t/stb" CARGO_BUILD_BUILD_DIR="C:/t/stb" TMP="C:/t/stbtmp" TEMP="C:/t/stbtmp" TMPDIR="C:/t/stbtmp"
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 RUSTC_WRAPPER= CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
for i in 1 2 3; do
cargo test --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --offline -j 4 --test $tgt -- --nocapture "$@" > "$G/test-$dim-$tgt.log" 2>&1; c=$?
[ $c = 0 ] && break; grep -q "STATUS_\|rustc.*crash\|internal compiler\|E0786" "$G/test-$dim-$tgt.log" || break; done
echo "EXIT $c" >> "$G/test-$dim-$tgt.log"
