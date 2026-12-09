#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/bh"; mkdir -p "$G" /c/t/bhtmp
export CARGO_TARGET_DIR='C:\t\bh' CARGO_BUILD_BUILD_DIR='C:\t\bhb' TMP='C:\t\bhtmp' TEMP='C:\t\bhtmp' CARGO_INCREMENTAL=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
DIR="/c/semio/🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️storage/📦️packages/🦀️rust"
run() { LOG="$G/$1.log"; shift; (cd "$DIR" && cargo "$@" -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config unstable.build-dir-new-layout=false) > "$LOG" 2>&1; echo "rc=$?" >> "$LOG"; }
run seed-debug test -p semio-framework-value-native-storage --lib
run seed-release test -p semio-framework-value-native-storage --lib --release
run seed-check check --tests -p semio-framework-value-retirement -p semio-framework-value-snapshot-read -p semio-framework-value-snapshot-projection -p semio-framework-value-native-owned -p semio-framework-value-native-record-machine -p semio-framework-value-native-schema-engine -p semio-framework-value-native-clone-engine -p semio-framework-value-retained-map -p semio-os-flow-host-read-authoring -p semio-plugin-tool-machine
