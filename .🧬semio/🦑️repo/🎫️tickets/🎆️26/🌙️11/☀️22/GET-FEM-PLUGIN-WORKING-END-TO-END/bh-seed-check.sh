#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/bh"; mkdir -p "$G" /c/t/bhtmp
export CARGO_TARGET_DIR='C:\t\bh' CARGO_BUILD_BUILD_DIR='C:\t\bhb' TMP='C:\t\bhtmp' TEMP='C:\t\bhtmp' CARGO_INCREMENTAL=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
DIR="/c/semio/🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️storage/📦️packages/🦀️rust"
for p in semio-framework-value-retirement semio-framework-value-snapshot-read semio-framework-value-snapshot-projection semio-framework-value-native-owned semio-framework-value-native-record-machine semio-framework-value-native-schema-engine semio-framework-value-native-clone-engine semio-framework-value-retained-map semio-os-flow-host-read-authoring semio-plugin-tool-machine semio-framework-job semio-framework-trace semio-framework-async-timer; do
 (cd "$DIR" && cargo check --tests -p $p -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config unstable.build-dir-new-layout=false) > "$G/chk-$p.log" 2>&1; echo "$p rc=$?" >> "$G/chk-summary.txt"
done
