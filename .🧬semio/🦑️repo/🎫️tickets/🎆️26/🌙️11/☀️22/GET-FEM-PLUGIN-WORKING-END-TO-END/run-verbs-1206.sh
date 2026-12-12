#!/usr/bin/env bash
# usage: run-verbs-1206.sh <2d|3d> ; builds and runs the declared_verbs law natively on lane fn5
dim=$1
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated/verbs-1206"
if [ $dim = 2d ]; then D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d"; else D="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d"; fi
mkdir -p /c/t/dvtmp; cd "$D/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust" || exit 2
export CARGO_TARGET_DIR="C:/t/fn5" CARGO_BUILD_BUILD_DIR="C:/t/fn5" TMP="C:/t/dvtmp" TEMP="C:/t/dvtmp" TMPDIR="C:/t/dvtmp"
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 RUSTC_WRAPPER= CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
for i in 1 2 3 4 5; do
cargo test --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --offline -j 5 --test editor_app declared_verbs > "$G/run-$dim.log" 2>&1; c=$?
[ $c = 0 ] && break
grep -q "STATUS_\|0xffffffff\|0xc0000\|rustc.*crash\|internal compiler\|E0786" "$G/run-$dim.log" || break
done
echo "EXIT $c" >> "$G/run-$dim.log"
