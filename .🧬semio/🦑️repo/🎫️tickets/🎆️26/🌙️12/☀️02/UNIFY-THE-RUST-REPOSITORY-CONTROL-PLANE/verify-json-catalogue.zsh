set -eu
ticket=${0:a:h}
generated="$ticket/🗑️generated"
deps="$generated/optimized/release/deps"
compiler="$HOME/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
args=()
for crate in semio_framework_pack_json serde_json semio_framework_value semio_framework_value_native_owned; do
 lib=("$deps/lib${crate}-"*.rlib)
 if [[ $crate = semio_framework_pack_json && -n ${SEMIO_TEST_JSON_LIBRARY:-} ]]; then lib=("$SEMIO_TEST_JSON_LIBRARY"); fi
 args+=(--extern "$crate=$lib[1]")
done
src='🧰️framework/🔨️modules/🎒️pack/🔤️json/🧪️tests/🔬️parse-differential/🦀️.rs'
"$compiler" --edition=2021 --test -Zpanic_abort_tests -C panic=abort -C opt-level=2 --crate-name pack_catalogue --out-dir "$generated" -L "dependency=$deps" "${args[@]}" "$src"
"$generated/pack_catalogue"
