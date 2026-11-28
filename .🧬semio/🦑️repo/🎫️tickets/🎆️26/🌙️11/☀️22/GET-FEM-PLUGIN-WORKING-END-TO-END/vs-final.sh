#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"; mkdir -p "$T/🗑️generated/vs" /c/t/vstmp
export CARGO_BUILD_BUILD_DIR='C:\t\vs' TMP='C:\t\vstmp' TEMP='C:\t\vstmp' TMPDIR='C:\t\vstmp' CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 RUSTC_WRAPPER= RUST_MIN_STACK=134217728
F="/c/semio/🧰️framework/🛍️products/💻️os/🔨️modules"; A="/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts"
C="--config build.rustc=\"rustc\" --config build.rustc-wrapper=\"\""
run(){ log="$T/🗑️generated/vs/final-$1.log"; dir="$2"; shift 2; (cd "$dir" && CARGO_TARGET_DIR='C:\t\vs' cargo test -j 3 --config 'build.rustc="rustc"' --config 'build.rustc-wrapper=""' "$@") > "$log" 2>&1; echo "rc=$?" >> "$log"; }
run b1 "$F/🏪️store/🧪️tests/🏙️bin-01/📦️packages/🦀️rust" -p semio-os-store-tests-01 --lib -- snapshot_read every_terminal a_lease_is returned_reads a_faulted lease_capacity
run b5 "$F/🏪️store/🧪️tests/🌅️bin-05/📦️packages/🦀️rust" -p semio-os-store-tests-05 --no-fail-fast
run vcs "$F/🌿️vcs/📦️packages/🦀️rust" -p semio-os-vcs --no-fail-fast
run f3law "$A/🧊️3d" -p semio-s-artifact-fem-3d-editor --test editor_app_2 -- --nocapture a_long_
run f3rep "$A/🧊️3d" -p semio-s-artifact-fem-3d-editor --test editor_live_cleanup -- --nocapture replacement_revokes
run f2law "$A/◻️2d" -p semio-s-artifact-fem-2d-editor --test editor_app_2 -- --nocapture a_long_
run f2rep "$A/◻️2d" -p semio-s-artifact-fem-2d-editor --test editor_live_cleanup -- --nocapture replacement_revokes
echo done > "$T/🗑️generated/vs/final-done"
