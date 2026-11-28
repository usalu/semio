#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; N=$T/🗑️generated/native-tests; G=$T/🗑️generated
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
E="/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu"
rc=0
cd "$E/🥣️shell-tests-docs-3/📦️packages/🦀️rust" || exit 1
cargo test -j 2 oversized > $G/lmsn-docs3.txt 2>&1; r=$?; echo "docs3 exit $r" >> $G/lmsn-docs3.txt; [ $r -ne 0 ] && rc=$r
cd "$E/🥧️shell-tests-docs-1/📦️packages/🦀️rust" || exit 1
cargo test -j 2 refused_pick > $G/lmsn-docs1.txt 2>&1; r=$?; echo "docs1 exit $r" >> $G/lmsn-docs1.txt; [ $r -ne 0 ] && rc=$r
echo "exit $rc" > $G/lmsn.done
exit $rc
