#!/usr/bin/env bash
# usage: stall-1206b-fw.sh <crate dir relative to plugin root> <log name> <cargo test args...>
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; G="$T/🗑️generated/stall-1206b"
P="/c/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
rel=$1; log=$2; shift 2
mkdir -p /c/t/stbtmp; cd "$P/$rel" || exit 2
unset CARGO_BUILD_BUILD_DIR; export CARGO_TARGET_DIR="C:/t/stb2" TMP="C:/t/stbtmp" TEMP="C:/t/stbtmp" TMPDIR="C:/t/stbtmp"
export CARGO_INCREMENTAL=0 RUST_MIN_STACK=134217728 RUSTC_WRAPPER= CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
for i in 1 2 3; do
cargo test --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' --offline -j 4 "$@" > "$G/$log.log" 2>&1; c=$?
[ $c = 0 ] && break; grep -q "STATUS_\|rustc.*crash\|internal compiler\|E0786" "$G/$log.log" || break; done
echo "EXIT $c" >> "$G/$log.log"
