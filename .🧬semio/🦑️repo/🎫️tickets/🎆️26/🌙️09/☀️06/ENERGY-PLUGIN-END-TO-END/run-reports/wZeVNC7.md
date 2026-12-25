# Native build wZeVNC7

## Summary

| Metric | Value |
|---|---|
| Wall | 4334.3 s |
| Compiled units | 1156 |
| Failed units | 2 |
| Unit CPU | 1.04 CPU-h |
| Mean CPU (whole build) | 47.2 % |
| Peak rustc resident (sum) | 3.29 GiB |
| Frozen samples | 643 |
| Peak swap used | 3.08 GiB |

## Phases

| Phase | From s | To s | Mean CPU |
|---|---|---|---|
| head | 0.0 | 38.4 | 42.8 % |
| compile | 38.4 | 4296.2 | 47.0 % |
| tail | 4296.2 | 4334.3 | 70.1 % |

## Passes

| Pass | Profile | Target | Start s | Wall s | Exit | Failed packages |
|---|---|---|---|---|---|---|
| prototype-00 | prototype | wasm32-wasip2 | 33.6 | 4263.9 | 101 | semio-hub-energy-component |

## Critical path

| Unit | Unblocked by | Evidence | Ready s | Start s | Wait s | Duration s |
|---|---|---|---|---|---|---|
| semio-framework-value-source-turn@semio_framework_value_source_turn (lib, host, prototype) | root | root | 77.2 | 77.2 | 0.0 | 0.0 |
| semio-framework-value-control-physical@semio_framework_value_control_physical (lib, host, prototype) | rmeta | owner-inferred | 77.2 | 77.5 | 0.3 | 0.0 |
| semio-framework-value-control-reply@semio_framework_value_control_reply (lib, host, prototype) | rmeta | owner-inferred | 77.5 | 78.5 | 1.0 | 0.0 |
| semio-framework-value-control-contract@semio_framework_value_control_contract (lib, host, prototype) | rmeta | owner-inferred | 78.5 | 78.8 | 0.3 | 0.0 |
| semio-framework-value-clone-selection@semio_framework_value_clone_selection (lib, host, prototype) | rmeta | owner-inferred | 78.8 | 91.9 | 13.1 | 0.0 |
| semio-framework-value-retained-clone@semio_framework_value_retained_clone (lib, host, prototype) | rmeta | owner-inferred | 91.9 | 92.8 | 0.9 | 0.0 |
| semio-framework-value-native-receiving-contract@semio_framework_value_native_receiving_contract (lib, host, prototype) | rmeta | owner-inferred | 92.8 | 100.3 | 7.5 | 0.0 |
| semio-framework-value-native-schema-engine@semio_framework_value_native_schema_engine (lib, host, prototype) | rmeta | owner-inferred | 100.3 | 100.8 | 0.4 | 0.0 |
| semio-framework-value-native-tree-engine@semio_framework_value_native_tree_engine (lib, host, prototype) | rmeta | owner-inferred | 100.8 | 103.8 | 3.0 | 0.0 |
| semio-framework-value-native-owned@semio_framework_value_native_owned (lib, host, prototype) | rmeta | owner-inferred | 103.8 | 104.1 | 0.4 | 0.0 |
| semio-s-artifact-energy-model-native-derive@semio_s_artifact_energy_model_native_derive (proc-macro, host, prototype) | full | owner-inferred | 104.1 | 1292.8 | 1188.7 | 2.5 |
| semio-s-artifact-energy-model-mut-lighting-gain-emission@semio_s_artifact_energy_model_mut_lighting_gain_emission (lib, wasm32-wasip2, prototype) | full | owner-inferred | 1295.3 | 2401.9 | 1106.5 | 1.6 |
| semio-s-artifact-energy-model-mutations@semio_s_artifact_energy_model_mutations (lib, wasm32-wasip2, prototype) | rmeta | owner-inferred | 2402.9 | 2427.7 | 24.8 | 409.3 |
| semio-s-artifact-energy-model-initialization@semio_s_artifact_energy_model_initialization (lib, wasm32-wasip2, prototype) | rmeta | owner-inferred | 2521.7 | 4212.7 | 1691.0 | 2.3 |
| semio-s-artifact-energy-model-viewer@semio_s_artifact_energy_model_viewer (lib, wasm32-wasip2, prototype) | rmeta | owner-inferred | 4213.9 | 4262.0 | 48.2 | 34.1 |
Dependency evidence: 0 exact, 13392 owner-inferred, 1 missing or ambiguous extern edges, 0 missing build-script links. Owner-inferred links match a unique same-pass output directory and crate name with compatible timing; missing evidence can shorten the path.

Critical path length: 4219.0 s.

## Top 20 units by CPU

| Unit | CPU s | Wall s | Peak GiB | Admission wait s |
|---|---|---|---|---|
| semio-s-artifact-energy-model-mutations@semio_s_artifact_energy_model_mutations (lib, wasm32-wasip2, prototype) | 392.7 | 409.3 | 3.36 | 0.0 |
| semio-s-artifact-energy-model-snapshot@semio_s_artifact_energy_model_snapshot (lib, wasm32-wasip2, prototype) | 135.4 | 164.2 | 2.02 | 8.2 |
| semio-s-artifact-energy-model-snapshot-state@semio_s_artifact_energy_model_snapshot_state (lib, wasm32-wasip2, prototype) | 87.2 | 89.8 | 2.85 | 39.2 |
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype) | 78.7 | 84.6 | 1.63 | 4.1 |
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype) | 68.8 | 74.4 | 1.55 | 35.8 |
| semio-s-artifact-stdio-txt-tests@semio_s_artifact_stdio_txt_tests (lib, wasm32-wasip2, prototype) | 68.7 | 71.2 | 1.57 | 1.6 |
| semio-s-artifact-stdio-semio-brep-member@semio_s_artifact_stdio_semio_brep_member (lib, wasm32-wasip2, prototype) | 54.3 | 59.5 | 1.15 | 1.9 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype) | 52.2 | 54.8 | 1.37 | 10.0 |
| semio-s-artifact-stdio-semio-model-member@semio_s_artifact_stdio_semio_model_member (lib, wasm32-wasip2, prototype) | 48.3 | 51.2 | 1.20 | 9.3 |
| semio-s-artifact-stdio-semio-kit-member@semio_s_artifact_stdio_semio_kit_member (lib, wasm32-wasip2, prototype) | 45.9 | 58.5 | 0.87 | 9.2 |
| semio-s-artifact-stdio-semio-graph-editor@semio_s_artifact_stdio_semio_graph_editor (lib, wasm32-wasip2, prototype) | 42.1 | 43.1 | 1.39 | 0.4 |
| semio-s-artifact-stdio-semio-cad-member@semio_s_artifact_stdio_semio_cad_member (lib, wasm32-wasip2, prototype) | 38.4 | 41.3 | 0.94 | 6.8 |
| semio-s-artifact-stdio-semio-document-member@semio_s_artifact_stdio_semio_document_member (lib, wasm32-wasip2, prototype) | 34.6 | 36.3 | 0.93 | 3.2 |
| semio-s-artifact-stdio-semio-animation-member@semio_s_artifact_stdio_semio_animation_member (lib, wasm32-wasip2, prototype) | 33.6 | 36.7 | 0.90 | 8.5 |
| semio-s-artifact-stdio-semio-table-member@semio_s_artifact_stdio_semio_table_member (lib, wasm32-wasip2, prototype) | 33.4 | 35.5 | 0.90 | 9.6 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype) | 32.9 | 34.9 | 1.04 | 4.1 |
| semio-s-artifact-energy-model-viewer@semio_s_artifact_energy_model_viewer (lib, wasm32-wasip2, prototype) | 31.1 | 34.1 | 1.17 | 0.0 |
| semio-plugin-runtime-ops@semio_plugin_runtime_ops (lib, wasm32-wasip2, prototype) | 27.6 | 29.0 | 0.58 | 2.5 |
| wasmparser@wasmparser (lib, host, prototype) | 27.6 | 0.0 | 0.54 | 0.0 |
| semio-s-artifact-energy-model-diff@semio_s_artifact_energy_model_diff (lib, wasm32-wasip2, prototype) | 26.9 | 27.5 | 1.25 | 2.7 |

## Top 20 units by peak

| Unit | Peak GiB | Predicted GiB | Wall s |
|---|---|---|---|
| semio-s-artifact-energy-model-mutations@semio_s_artifact_energy_model_mutations (lib, wasm32-wasip2, prototype) | 3.36 | 0.62 | 409.3 |
| semio-s-artifact-energy-model-snapshot-state@semio_s_artifact_energy_model_snapshot_state (lib, wasm32-wasip2, prototype) | 2.85 | 3.17 | 89.8 |
| semio-s-artifact-energy-model-snapshot@semio_s_artifact_energy_model_snapshot (lib, wasm32-wasip2, prototype) | 2.02 | 2.03 | 164.2 |
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype) | 1.63 | 1.83 | 84.6 |
| semio-s-artifact-stdio-txt-tests@semio_s_artifact_stdio_txt_tests (lib, wasm32-wasip2, prototype) | 1.57 | 1.87 | 71.2 |
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype) | 1.55 | 1.76 | 74.4 |
| semio-s-artifact-stdio-semio-graph-editor@semio_s_artifact_stdio_semio_graph_editor (lib, wasm32-wasip2, prototype) | 1.39 | 1.57 | 43.1 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype) | 1.37 | 1.73 | 54.8 |
| semio-framework-kernel@semio_framework_kernel (lib, wasm32-wasip2, prototype) | 1.28 | 0.00 | 0.0 |
| semio-s-artifact-energy-model-diff@semio_s_artifact_energy_model_diff (lib, wasm32-wasip2, prototype) | 1.25 | 1.43 | 27.5 |
| semio-s-artifact-stdio-semio-model-member@semio_s_artifact_stdio_semio_model_member (lib, wasm32-wasip2, prototype) | 1.20 | 1.38 | 51.2 |
| semio-s-artifact-energy-model-viewer@semio_s_artifact_energy_model_viewer (lib, wasm32-wasip2, prototype) | 1.17 | 0.65 | 34.1 |
| semio-s-artifact-stdio-semio-brep-member@semio_s_artifact_stdio_semio_brep_member (lib, wasm32-wasip2, prototype) | 1.15 | 1.41 | 59.5 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype) | 1.04 | 1.19 | 34.9 |
| semio-s-artifact-stdio-semio-cad-member@semio_s_artifact_stdio_semio_cad_member (lib, wasm32-wasip2, prototype) | 0.94 | 1.08 | 41.3 |
| semio-s-artifact-stdio-semio-document-member@semio_s_artifact_stdio_semio_document_member (lib, wasm32-wasip2, prototype) | 0.93 | 1.08 | 36.3 |
| semio-s-artifact-stdio-semio-animation-member@semio_s_artifact_stdio_semio_animation_member (lib, wasm32-wasip2, prototype) | 0.90 | 1.03 | 36.7 |
| semio-s-artifact-stdio-semio-brep-snapshot@semio_s_artifact_stdio_semio_brep_snapshot (lib, wasm32-wasip2, prototype) | 0.90 | 1.09 | 19.7 |
| semio-s-artifact-stdio-semio-table-member@semio_s_artifact_stdio_semio_table_member (lib, wasm32-wasip2, prototype) | 0.90 | 1.03 | 35.5 |
| semio-framework-manifest-arg-schema@semio_framework_manifest_arg_schema (lib, wasm32-wasip2, prototype) | 0.89 | 0.00 | 0.0 |

## Idle windows

| From s | To s | Mean CPU | Cause |
|---|---|---|---|
| 88.1 | 134.2 | 36 % | dependency-blocked |
| 170.2 | 216.2 | 33 % | dependency-blocked |
| 773.2 | 889.3 | 28 % | memory-blocked |
| 893.3 | 949.3 | 29 % | memory-blocked |
| 953.3 | 997.4 | 34 % | memory-blocked |
| 1433.7 | 1489.8 | 30 % | dependency-blocked |
| 1708.1 | 1792.2 | 29 % | dependency-blocked |
| 2669.8 | 2725.9 | 22 % | memory-blocked |
| 2729.9 | 2785.9 | 35 % | memory-blocked |
| 2911.1 | 2967.1 | 29 % | dependency-blocked |
| 3001.1 | 3115.4 | 38 % | dependency-blocked |
| 3135.5 | 3253.6 | 30 % | dependency-blocked |
| 3257.6 | 3295.6 | 48 % | dependency-blocked |
| 3407.7 | 3463.7 | 37 % | dependency-blocked |
| 3872.9 | 4095.5 | 34 % | dependency-blocked |
| 4131.5 | 4167.6 | 31 % | dependency-blocked |

## Relink fan-out (L9)

| Library | Components | Mean component unit s | Fan-out cost s |
|---|---|---|---|

## Stage overlap

2 stage(s), 25.6 s of stage time; 0 (0.0 s) started while units still compiled, 2 (25.6 s) after the last unit.

## Compiler errors

~~~~text
[prototype-00] semio-s-artifact-energy-model-export@0.1.0 semio_s_artifact_energy_model_export: error[E0609]: no field `refusal` on type `Triangulation`
[prototype-00] semio-s-artifact-energy-model-export@0.1.0 semio_s_artifact_energy_model_export:   --> semio-s-artifact-energy-model-export-0.1.0/../../🧵️serializers/🗿️artifacts/🧿️semio/🔖️v1/🔺️mesh/🦀️.rs:33:42
[prototype-00] semio-s-artifact-energy-model-export@0.1.0 semio_s_artifact_energy_model_export:    |
[prototype-00] semio-s-artifact-energy-model-export@0.1.0 semio_s_artifact_energy_model_export: 33 |     if let Some(refusal) = triangulation.refusal {
[prototype-00] semio-s-artifact-energy-model-export@0.1.0 semio_s_artifact_energy_model_export:    |                                          ^^^^^^^ unknown field
[prototype-00] semio-s-artifact-energy-model-export@0.1.0 semio_s_artifact_energy_model_export:    |
[prototype-00] semio-s-artifact-energy-model-export@0.1.0 semio_s_artifact_energy_model_export:    = note: available fields are: `vertices`, `triangles`
~~~~

## Cargo errors

| Metric | Value |
|---|---|
| prototype-00 | error: could not compile `semio-s-artifact-energy-model-export` (lib) due to 1 previous error; 13 warnings emitted |
| prototype-00 | error: could not compile `semio-s-artifact-stdio-semio-presentation-member` (lib) |
| prototype-00 | Caused by: |
| prototype-00 |   process didn't exit successfully: `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/bin/rustc-wrapper-65d07eac5a6a22e7-f03df042 rustc --crate-name semio_s_artifact_stdio_semio_presentation_member --edition=2021 '/Users/ueli/.l/3f08/c/9d498d913975/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/👥️member/📦️packages/🦀️rust/../../🦀️.rs' --error-format=json --json=… |

## Cargo diagnostics

| Metric | Value |
|---|---|
| prototype-00 | {"$message_type":"diagnostic","message":"use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency","code":{"code":"deprecated","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-control-contract-0.1.0/../../🏭️construction/🦀️.rs","byte_start":12284,"byte_end":12296,"line_start":96,"line_end":96,"column_start… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-retirement-contract-0.1.0/../../🦀️.rs","byte_start":20716,"byte_end":20733,"line_start":184,"line_end":184,"column_start":104,"column_end":121,"is_primary":true,"text":[{"text":"pub fn record_retirement_work(e… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-receiving-0.1.0/../../🦀️.rs","byte_start":10286,"byte_end":10321,"line_start":79,"line_end":79,"column_start":197,"column_end":232,"is_primary":true,"text":[{"text":" pub fn retire_finished_work_proof(&mut sel… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-receiving-frame-0.1.0/../../🦀️.rs","byte_start":145776,"byte_end":145801,"line_start":681,"line_end":681,"column_start":194,"column_end":219,"is_primary":true,"text":[{"text":"  let sizes=[std::mem::siz… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-clone-source-0.1.0/../../🎟️admission/🧭️projection.rs","byte_start":15885,"byte_end":15911,"line_start":90,"line_end":90,"column_start":287,"column_end":313,"is_primary":true,"text":[{"text":" pub(crate) fn tr… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-retained-clone-0.1.0/../../🔗️alias/🦀️.rs","byte_start":941,"byte_end":1050,"line_start":4,"line_end":4,"column_start":705,"column_end":814,"is_primary":true,"text":[{"text":"pub trait RetainedAlias:RetireOwne… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-decoding-loan-0.1.0/../../../🦀️.rs","byte_start":23174,"byte_end":23208,"line_start":87,"line_end":87,"column_start":321,"column_end":355,"is_primary":true,"text":[{"text":" pub fn with_encoding_receive… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-receiver-protocol-0.1.0/🦀️.rs","byte_start":62185,"byte_end":62219,"line_start":368,"line_end":368,"column_start":94,"column_end":128,"is_primary":true,"text":[{"text":" pub fn poll<P>(&mut self,control… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-persistent-0.1.0/../../../🌳️roots/../🔗️persistent/🧳️read/🦀️.rs","byte_start":2590,"byte_end":2615,"line_start":19,"line_end":19,"column_start":461,"column_end":486,"is_primary":true,"text":[{"text":" pub fn… |
| prototype-00 | {"$message_type":"diagnostic","message":"unused imports: `NativeFieldMatch`, `NativeRecordKey`, `NativeRecordMatcher`, `NativeSchemaKeySource`, `NativeTreeKind`, `RetainedCloneBinding`, `RetainedCloneProgress`, and `native_close_settle`","code":{"code":"unused_imports","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-owned-0.1.0/../../🌳️value/🔀️variant/🦀… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-factory-0.1.0/../../🦀️.rs","byte_start":12353,"byte_end":12464,"line_start":106,"line_end":106,"column_start":153,"column_end":264,"is_primary":true,"text":[{"text":"    pub fn close_into<'reply>(&mut self,ori… |
| prototype-00 | {"$message_type":"diagnostic","message":"use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency","code":{"code":"deprecated","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-control-contract-0.1.0/../../🏭️construction/🦀️.rs","byte_start":12284,"byte_end":12296,"line_start":96,"line_end":96,"column_start… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-retirement-contract-0.1.0/../../🦀️.rs","byte_start":20716,"byte_end":20733,"line_start":184,"line_end":184,"column_start":104,"column_end":121,"is_primary":true,"text":[{"text":"pub fn record_retirement_work(e… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-receiving-0.1.0/../../🦀️.rs","byte_start":10324,"byte_end":10399,"line_start":79,"line_end":79,"column_start":235,"column_end":310,"is_primary":true,"text":[{"text":" pub fn retire_finished_work_proof(&mut sel… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-receiving-frame-0.1.0/../../🦀️.rs","byte_start":145776,"byte_end":145801,"line_start":681,"line_end":681,"column_start":194,"column_end":219,"is_primary":true,"text":[{"text":"  let sizes=[std::mem::siz… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-clone-source-0.1.0/../../🎟️admission/🦀️.rs","byte_start":6991,"byte_end":7025,"line_start":29,"line_end":29,"column_start":67,"column_end":101,"is_primary":true,"text":[{"text":" pub fn finish_projection_dema… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-retained-clone-0.1.0/../../🔗️alias/🦀️.rs","byte_start":1017,"byte_end":1049,"line_start":4,"line_end":4,"column_start":781,"column_end":813,"is_primary":true,"text":[{"text":"pub trait RetainedAlias:RetireOwn… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-job-payload-0.1.0/../../🪙️return-escrow/🦀️.rs","byte_start":23967,"byte_end":23992,"line_start":163,"line_end":163,"column_start":699,"column_end":724,"is_primary":true,"text":[{"text":" pub fn birth_demand()->(usi… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-job-return-escrow-publication-0.1.0/../../🦀️.rs","byte_start":20469,"byte_end":20493,"line_start":122,"line_end":122,"column_start":111,"column_end":135,"is_primary":true,"text":[{"text":" pub fn handback_demand()->… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-decoding-continuation-0.1.0/../../🦀️.rs","byte_start":17991,"byte_end":18059,"line_start":90,"line_end":90,"column_start":162,"column_end":230,"is_primary":true,"text":[{"text":" pub fn with_terminal_wo… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-job-return-budget-0.1.0/../../📦️stock/🦀️.rs","byte_start":3394,"byte_end":3419,"line_start":25,"line_end":25,"column_start":293,"column_end":318,"is_primary":true,"text":[{"text":"pub fn original_return_stock_settl… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-decoding-loan-0.1.0/../../../🦀️.rs","byte_start":23174,"byte_end":23208,"line_start":87,"line_end":87,"column_start":321,"column_end":355,"is_primary":true,"text":[{"text":" pub fn with_encoding_receive… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-receiver-protocol-0.1.0/🦀️.rs","byte_start":62185,"byte_end":62219,"line_start":368,"line_end":368,"column_start":94,"column_end":128,"is_primary":true,"text":[{"text":" pub fn poll<P>(&mut self,control… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-persistent-0.1.0/../../../🌳️roots/../🔗️persistent/🧳️read/🦀️.rs","byte_start":2590,"byte_end":2615,"line_start":19,"line_end":19,"column_start":461,"column_end":486,"is_primary":true,"text":[{"text":" pub fn… |
| prototype-00 | {"$message_type":"diagnostic","message":"unused imports: `NativeFieldMatch`, `NativeRecordKey`, `NativeRecordMatcher`, `NativeSchemaKeySource`, `NativeTreeKind`, `RetainedCloneBinding`, `RetainedCloneProgress`, and `native_close_settle`","code":{"code":"unused_imports","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-owned-0.1.0/../../🌳️value/🔀️variant/🦀… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-factory-0.1.0/../../🦀️.rs","byte_start":12353,"byte_end":12464,"line_start":106,"line_end":106,"column_start":153,"column_end":264,"is_primary":true,"text":[{"text":"    pub fn close_into<'reply>(&mut self,ori… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-paged-0.1.0/../../🎮️append/🦀️.rs","byte_start":17939,"byte_end":17965,"line_start":134,"line_end":134,"column_start":254,"column_end":280,"is_primary":true,"text":[{"text":" fn close_original_step(&mut self,o… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-decode-handoff-0.1.0/../../🦀️.rs","byte_start":9345,"byte_end":9411,"line_start":54,"line_end":54,"column_start":173,"column_end":239,"is_primary":true,"text":[{"text":" pub fn begin_receipt_payout(&mut… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-replication-retained-field-0.1.0/../../🦀️.rs","byte_start":11446,"byte_end":11497,"line_start":80,"line_end":80,"column_start":61,"column_end":112,"is_primary":true,"text":[{"text":" pub fn release_into<'r>(slot:&mu… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unuse |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-job-payload-0.1.0/../../🪙️return-escrow/🦀️.rs","byte_start":23967,"byte_end":23992,"line_start":163,"line_end":163,"column_start":699,"column_end":724,"is_primary":true,"text":[{"text":" pub fn birth_demand()->(usi… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-job-return-escrow-publication-0.1.0/../../🦀️.rs","byte_start":20469,"byte_end":20493,"line_start":122,"line_end":122,"column_start":111,"column_end":135,"is_primary":true,"text":[{"text":" pub fn handback_demand()->… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-decoding-continuation-0.1.0/../../🦀️.rs","byte_start":17946,"byte_end":17976,"line_start":90,"line_end":90,"column_start":117,"column_end":147,"is_primary":true,"text":[{"text":" pub fn with_terminal_wo… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-job-return-budget-0.1.0/../../📦️stock/🦀️.rs","byte_start":3394,"byte_end":3419,"line_start":25,"line_end":25,"column_start":293,"column_end":318,"is_primary":true,"text":[{"text":"pub fn original_return_stock_settl… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-decode-handoff-0.1.0/../../🦀️.rs","byte_start":9345,"byte_end":9411,"line_start":54,"line_end":54,"column_start":173,"column_end":239,"is_primary":true,"text":[{"text":" pub fn begin_receipt_payout(&mut… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-replication-retained-field-0.1.0/../../🦀️.rs","byte_start":11446,"byte_end":11497,"line_start":80,"line_end":80,"column_start":61,"column_end":112,"is_primary":true,"text":[{"text":" pub fn release_into<'r>(slot:&mu… |
| prototype-00 | {"$message_type":"diagnostic","message":"private item shadows public glob re-export","code":{"code":"hidden_glob_reexports","explanation":null},"level":"warning","spans":[{"file_name":"semio-ui-contract-components-0.1.0/../../🦀️.rs","byte_start":3276,"byte_end":3307,"line_start":70,"line_end":70,"column_start":32,"column_end":63,"is_primary":true,"text":[{"text":"use semio_ui_contract_budget::{TR… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-ui-contract-0.1.0/../../♿️accessibility/🦀️.rs","byte_start":15075,"byte_end":15102,"line_start":278,"line_end":278,"column_start":100,"column_end":127,"is_primary":true,"text":[{"text":"        crate::Component::Container(pro… |
| prototype-00 | {"$message_type":"diagnostic","message":"private item shadows public glob re-export","code":{"code":"hidden_glob_reexports","explanation":null},"level":"warning","spans":[{"file_name":"semio-ui-contract-components-0.1.0/../../🦀️.rs","byte_start":3276,"byte_end":3307,"line_start":70,"line_end":70,"column_start":32,"column_end":63,"is_primary":true,"text":[{"text":"use semio_ui_contract_budget::{TR… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-ui-contract-0.1.0/../../♿️accessibility/🦀️.rs","byte_start":15075,"byte_end":15102,"line_start":278,"line_end":278,"column_start":100,"column_end":127,"is_primary":true,"text":[{"text":"        crate::Component::Container(pro… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-ui-contract-validation-0.1.0/../../🚫️contract-violations-and-validation/🦀️.rs","byte_start":4264,"byte_end":4288,"line_start":93,"line_end":93,"column_start":70,"column_end":94,"is_primary":true,"text":[{"text":"pub const UI… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-os-store-document-0.1.0/../../📜️history/💧️hydration/📥️metadata/🦀️.rs","byte_start":1638,"byte_end":1664,"line_start":17,"line_end":17,"column_start":63,"column_end":89,"is_primary":true,"text":[{"text":"   if self.operatio… |
| prototype-00 | {"$message_type":"diagnostic","message":"unreachable statement","code":{"code":"unreachable_code","explanation":null},"level":"warning","spans":[{"file_name":"semio-plugin-decl-views-0.1.0/../../🕳️empty-lanes/🦀️.rs","byte_start":5708,"byte_end":5742,"line_start":85,"lin |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-kernel-json-0.1.0/../../🖼️ui/🦀️.rs","byte_start":12668," |
| prototype-00 | [unit-cache] unit semio_s_artifact_energy_model_snapshot_state@semio_s_artifact_energy_model_snapshot_state|wasm32-wasip2|prototype|lib peaked at 2922 MB, above the library budget of 1536 MB (16g worker class); it is not on the carving list: carve it along the domain taxonomy or declare it / Einheit semio_s_artifact_energy_model_snapshot_state@semio_s_artifact_energy_model_snapshot_state|wasm32-wa… |
| prototype-00 | error: could not compile `semio-s-artifact-energy-model-export` (lib) due to 1 previous error; 13 warnings emitted |
| prototype-00 | error: could not compile `semio-s-artifact-stdio-semio-presentation-member` (lib) |
| prototype-00 | Caused by: |
| prototype-00 |   process didn't exit successfully: `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/bin/rustc-wrapper-65d07eac5a6a22e7-f03df042 rustc --crate-name semio_s_artifact_stdio_semio_presentation_member --edition=2021 '/Users/ueli/.l/3f08/c/9d498d913975/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📽️presentation/👥️member/📦️packages/🦀️rust/../../🦀️.rs' --error-format=json --json=… |

## Stage cache

| Metric | Value |
|---|---|
| Root | /Users/ueli/.l/3f08/x/p-16c1dec9/m/components/stages |
| Local hits | 0 |
| Fleet hits | 0 |
| Misses | 0 |
| Restored MiB | 0.0 |
| Stored MiB | 0.0 |

## Provenance custody

| Metric | Value |
|---|---|
| Files hashed | 6371 |
| Body bytes read | 15125402846 |
| Distinct file bytes | 7562701423 |
| Reads per file (max) | 2 |
| Final recheck | not reached |
