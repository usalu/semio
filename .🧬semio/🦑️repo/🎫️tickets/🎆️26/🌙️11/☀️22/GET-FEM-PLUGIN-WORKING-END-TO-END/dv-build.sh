#!/usr/bin/env bash
# usage: b2.sh <2d|3d> <lane> <test target> [cargo args] ; builds a test target natively
dim=$1; lane=$2; tgt=$3; shift 3
G="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/🗑️generated/dv"
if [ $dim = 2d ]; then D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"; else D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"; fi
mkdir -p /c/t/dvtmp; cd "$D/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust" || exit 2
export CARGO_TARGET_DIR="C:/t/$lane" CARGO_BUILD_BUILD_DIR="C:/t/$lane" TMP="C:/t/dvtmp" TEMP="C:/t/dvtmp" TMPDIR="C:/t/dvtmp"
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 RUSTC_WRAPPER= CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
for i in 1 2 3; do
cargo test --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --offline -j 4 --test $tgt --no-run "$@" > "$G/build-$dim.log" 2>&1; c=$?
[ $c = 0 ] && break; grep -q "error\[E0786\]\|STATUS_\|rustc.*crash\|internal compiler" "$G/build-$dim.log" || break; done
echo "EXIT $c" >> "$G/build-$dim.log"
