. /private/tmp/claude-501/s/407067208207/scratchpad/env.sh; cd "$P/stub"; O=out
export RC=$(cd "$R" && rustup which rustc)
rc(){ n=$1; src=$2; shift 2; $RC --edition 2021 -A warnings --crate-name "$n" --crate-type rlib --out-dir $O -L $O "$@" "$src" || exit 1; }
X="--extern derives --extern semio_framework_value --extern semio_framework_value_native_owned --extern semio_framework_dsl_record --extern semio_os_kernel --extern semio_framework_schema=$O/libsemio_framework_value.rlib --extern semio_framework_value_derive=$O/libsemio_framework_value.rlib --extern semio_framework_dsl_record_derive=$O/libsemio_framework_value.rlib --extern semio_framework_schema_registry --extern semio_framework_pack_json=$O/libsemio_framework_value.rlib --extern semio_s_plugin_norm_compliance"
if [ "$1" = stubs ]; then
$RC --edition 2021 --crate-name derives --crate-type proc-macro --out-dir $O derives.rs || exit 1
rc semio_framework_value value.rs --extern derives; rc semio_framework_value_native_owned native_owned.rs --extern semio_framework_value; rc semio_framework_dsl_record dsl_record.rs --extern semio_framework_value --extern semio_framework_value_native_owned; rc semio_os_kernel kernel.rs --extern semio_framework_value; rc semio_framework_schema_registry registry.rs; rc semio_s_plugin_norm_compliance compliance.rs --extern semio_framework_value; fi
rc semio_s_plugin_norm_app_surface surface.rs --extern semio_framework_value --extern semio_s_plugin_norm_compliance
X="$X --extern semio_s_plugin_norm_app_surface"
M="--extern semio_s_artifact_norm_vdi3805_model"; K="--extern semio_s_artifact_norm_vdi3805_checks"; E="--extern semio_s_artifact_norm_vdi3805_inferences_check_evidence"; Q="--extern semio_s_artifact_norm_vdi3805_inferences_sheet_checks"
rc semio_s_artifact_norm_vdi3805_model model.rs $=X
rc semio_s_artifact_norm_vdi3805_checks "$I/⚖️checks/🦀️.rs" $=X $=M
rc semio_s_artifact_norm_vdi3805_inferences_check_evidence "$I/🧰️check-evidence/📦️packages/🦀️rust/🦀️.rs" $=X $=M $=K
rc semio_s_artifact_norm_vdi3805_inferences_sheet_checks "$I/🧱️sheet-checks/📦️packages/🦀️rust/🦀️.rs" $=X $=M $=K $=E
sed -e "s#\"\\([^\"]*\\)🦀️.rs\"\\]#\"$I/\\1🦀️.rs\"]#" -e '/^pub mod units/d;/^pub use units/d;/🧮️units/d' "$I/🦀️.rs" | grep -v 'include_str' > inf.rs
sed -i '' -e '/inference: ::semio/,/^    }/{/inference/!d;s/.*/inference: ::semio_framework_schema_registry::FacetLeaves{rust:"",typescript:"",graphql:"",json_schema:"",proto:""}}/;}' inf.rs
rc semio_s_artifact_norm_vdi3805_inferences inf.rs $=X $=M $=K $=E $=Q
$RC --edition 2021 --crate-name semio_framework_async_macros --crate-type proc-macro --out-dir $O asyncm.rs || exit 1
L="$=X $=M $=K $=E $=Q --extern semio_s_artifact_norm_vdi3805_inferences --extern semio_framework_async_macros=$O/libsemio_framework_async_macros.dylib"
$RC --edition 2021 -A warnings -O -o out/law -L $O $=L law.rs || exit 1
t(){ $RC --edition 2021 -A warnings -O --test --crate-name $1 -o out/$1 -L $O $=L $2 || exit 1; }
t t1 t1.rs
t t2 "$I/🧪️tests/🔬️published-record-corrections/🦀️.rs"
echo ALL-OK
