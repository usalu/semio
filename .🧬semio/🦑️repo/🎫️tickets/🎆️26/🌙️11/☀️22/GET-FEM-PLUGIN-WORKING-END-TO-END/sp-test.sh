#!/usr/bin/env bash
T="/c/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END"
G="$T/🗑️generated/sp"; mkdir -p "$G"
export TMP='C:\t\sptmp' TEMP='C:\t\sptmp' TMPDIR='C:\t\sptmp' CARGO_INCREMENTAL=0 CARGO_TARGET_DIR='C:\t\sp' CARGO_BUILD_BUILD_DIR='C:\t\sp' RUSTC_WRAPPER= RUST_MIN_STACK=134217728
mkdir -p /c/t/sptmp
for D in 🧊️3d ◻️2d; do
  cd "/c/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/$D" || exit 2
  P=semio-s-artifact-fem-3d-editor; [ "$D" != "🧊️3d" ] && P=semio-s-artifact-fem-2d-editor
  cargo test -j 4 --config profile.dev.debug=0 --config profile.test.debug=0 --config 'profile.dev.package."*".opt-level=2' --config 'profile.test.package."*".opt-level=2' --config unstable.build-dir-new-layout=false -p $P --test editor_app --no-fail-fast > "$G/ea-$D.log" 2>&1
  echo "rc=$?" >> "$G/ea-$D.log"
done
echo ALLDONE > "$G/ea-done"
