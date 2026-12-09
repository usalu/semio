#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/bh"; mkdir -p "$G" /c/t/bhtmp
export CARGO_TARGET_DIR='C:\t\bh' CARGO_BUILD_BUILD_DIR='C:\t\bhb' TMP='C:\t\bhtmp' TEMP='C:\t\bhtmp' CARGO_INCREMENTAL=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
DIR="/c/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🧵️tests-14-2/📦️packages/🦀️rust"; LOG="$G/$1.log"; shift
(cd "$DIR" && cargo test -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config unstable.build-dir-new-layout=false --config profile.dev.debug=0 --config profile.test.debug=0 "$@") > "$LOG" 2>&1
echo "rc=$?" >> "$LOG"
