#!/usr/bin/env bash
# usage: native-fem-suite-2026-12-05.sh <name> <dir-relative-to-fem> <lane> <cargo "$CMD" args...>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated/native-2026-12-05"
CMD=${CMD:-test}; [ "$CMD" = test ] && NFF=--no-fail-fast; name=$1; dir=$2; lane=$3; shift 3
mkdir -p "$G" /s/t/femtmp
cd "/c/semio/✏️s/🔌️plugins/🏗️fem/$dir" || exit 2
export CARGO_TARGET_DIR="C:/t/$lane" CARGO_BUILD_BUILD_DIR="C:/t/$lane" TMP="C:/t/femtmp" TEMP="C:/t/femtmp" TMPDIR="C:/t/femtmp"
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 RUSTC_WRAPPER= CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cargo "$CMD" --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --offline --locked -j 4 $NFF "$@" > "$G/$name.log" 2>&1
echo "EXIT $?" >> "$G/$name.log"
