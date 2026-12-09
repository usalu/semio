#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/bh"
export CARGO_TARGET_DIR='C:\t\bh' CARGO_BUILD_BUILD_DIR='C:\t\bhb' TMP='C:\t\bhtmp' TEMP='C:\t\bhtmp' CARGO_INCREMENTAL=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
R=/c/semio/🧰️framework
chk() { (cd "$1" && cargo check -p $2 -j 4 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --config unstable.build-dir-new-layout=false) > "$G/c2-$2.log" 2>&1; echo "$2 rc=$?" >> "$G/chk2-summary.txt"; }
chk "$R/🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️storage/📦️packages/🦀️rust" semio-framework-value-snapshot-projection
chk "$R/🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️storage/📦️packages/🦀️rust" semio-framework-job
d=$(dirname "$(git -C /c/semio ls-files '*flow/🖥️host/📥️evaluation-source/🔎️read/✏️authoring/📦️packages/🦀️rust/Cargo.toml' | head -1 | sed 's|^|/c/semio/|')"); echo "flow dir $d" >> "$G/chk2-summary.txt"
chk "$d" semio-os-flow-host-read-authoring
d=$(dirname "$(git -C /c/semio ls-files '*🛠️tool-machine/📦️packages/🦀️rust/Cargo.toml' | head -1 | sed 's|^|/c/semio/|')"); echo "tm dir $d" >> "$G/chk2-summary.txt"
chk "$d" semio-plugin-tool-machine
