#!/bin/zsh
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END"; N=$T/🗑️generated/native-tests; G=$T/🗑️generated
R=/Users/ueli/Documents/semio
export PATH="$R/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f:$PATH"
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$N/target CARGO_BUILD_BUILD_DIR=$N/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off
cd "$R/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions/🪛️tests-09-2/📦️packages/🦀️rust" || exit 1
cargo test -j 2 --no-fail-fast -p semio-plugin-tests-09-2 -- select_all granularity > $G/sa-framework.txt 2>&1; a=$?
cd "$R/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust" || exit 1
cargo test -j 2 --no-fail-fast -p semio-s-artifact-process-process3d-editor --lib -- flat_geometry > $G/sa-process.txt 2>&1; b=$?
cd "$R/🧰️framework/🔨️modules/🎠️kernel/📜️history/📦️packages/🦀️rust" || exit 1
cargo test -j 2 --no-fail-fast -p semio-framework-kernel-history framework_notices > $G/sa-kernel.txt 2>&1; c=$?
echo "exit framework=$a process=$b kernel=$c" > $G/sa.done
