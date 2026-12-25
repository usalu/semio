# Native build wiOsBdS

## Summary

| Metric | Value |
|---|---|
| Wall | 2366.3 s |
| Compiled units | 1074 |
| Failed units | 0 |
| Unit CPU | 0.90 CPU-h |
| Mean CPU (whole build) | 62.1 % |
| Peak rustc resident (sum) | 2.06 GiB |
| Frozen samples | 12 |
| Peak swap used | 3.83 GiB |

## Phases

| Phase | From s | To s | Mean CPU |
|---|---|---|---|
| head | 0.0 | 109.5 | 79.9 % |
| compile | 109.5 | 2334.3 | 61.2 % |
| tail | 2334.3 | 2366.3 | 64.1 % |

## Passes

| Pass | Profile | Target | Start s | Wall s | Exit | Failed packages |
|---|---|---|---|---|---|---|
| prototype-00 | prototype | wasm32-wasip2 | 98.0 | 2237.1 | 101 | semio-hub-energy-component |

## Critical path

| Unit | Unblocked by | Evidence | Ready s | Start s | Wait s | Duration s |
|---|---|---|---|---|---|---|
| semio-framework-schema-registry@semio_framework_schema_registry (lib, wasm32-wasip2, prototype) | root | root | 170.0 | 170.0 | 0.0 | 0.0 |
| semio-s-artifact-stdio-xlsx-base-descriptor@semio_s_artifact_stdio_xlsx_base_descriptor (lib, wasm32-wasip2, prototype) | rmeta | owner-inferred | 170.0 | 2328.5 | 2158.6 | 0.1 |
| semio-s-artifact-stdio-xlsx@semio_s_artifact_stdio_xlsx (lib, wasm32-wasip2, prototype) | rmeta | owner-inferred | 2328.6 | 2329.0 | 0.4 | 5.3 |
Dependency evidence: 0 exact, 11944 owner-inferred, 0 missing or ambiguous extern edges, 0 missing build-script links. Owner-inferred links match a unique same-pass output directory and crate name with compatible timing; missing evidence can shorten the path.

Critical path length: 2164.3 s.

## Top 20 units by CPU

| Unit | CPU s | Wall s | Peak GiB | Admission wait s |
|---|---|---|---|---|
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype) | 90.2 | 114.8 | 1.55 | 27.3 |
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype) | 76.6 | 88.0 | 1.52 | 4.1 |
| semio-s-artifact-stdio-txt-tests@semio_s_artifact_stdio_txt_tests (lib, wasm32-wasip2, prototype) | 71.1 | 74.9 | 1.64 | 0.0 |
| semio-s-artifact-stdio-semio-brep-member@semio_s_artifact_stdio_semio_brep_member (lib, wasm32-wasip2, prototype) | 67.0 | 82.8 | 1.23 | 0.0 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype) | 64.3 | 75.0 | 1.43 | 0.0 |
| semio-s-artifact-stdio-semio-model-member@semio_s_artifact_stdio_semio_model_member (lib, wasm32-wasip2, prototype) | 61.5 | 71.9 | 1.19 | 0.0 |
| semio-s-artifact-stdio-semio-document-member@semio_s_artifact_stdio_semio_document_member (lib, wasm32-wasip2, prototype) | 54.9 | 77.4 | 0.84 | 23.9 |
| semio-s-artifact-stdio-semio-presentation-member@semio_s_artifact_stdio_semio_presentation_member (lib, wasm32-wasip2, prototype) | 49.4 | 50.4 | 1.28 | 0.0 |
| semio-s-artifact-stdio-semio-graph-editor@semio_s_artifact_stdio_semio_graph_editor (lib, wasm32-wasip2, prototype) | 43.6 | 44.9 | 1.37 | 0.0 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype) | 38.5 | 45.4 | 0.98 | 0.0 |
| semio-s-artifact-stdio-semio-object-member@semio_s_artifact_stdio_semio_object_member (lib, wasm32-wasip2, prototype) | 38.4 | 53.8 | 0.83 | 15.2 |
| semio-s-artifact-stdio-semio-mesh-member@semio_s_artifact_stdio_semio_mesh_member (lib, wasm32-wasip2, prototype) | 38.4 | 42.6 | 0.88 | 82.8 |
| semio-s-artifact-stdio-semio-table-member@semio_s_artifact_stdio_semio_table_member (lib, wasm32-wasip2, prototype) | 38.1 | 40.5 | 0.89 | 0.0 |
| semio-s-artifact-stdio-semio-kit-member@semio_s_artifact_stdio_semio_kit_member (lib, wasm32-wasip2, prototype) | 33.1 | 38.5 | 0.87 | 0.0 |
| semio-s-artifact-stdio-semio-animation-member@semio_s_artifact_stdio_semio_animation_member (lib, wasm32-wasip2, prototype) | 32.6 | 33.7 | 0.90 | 0.0 |
| semio-s-artifact-stdio-semio-value-member@semio_s_artifact_stdio_semio_value_member (lib, wasm32-wasip2, prototype) | 31.8 | 41.8 | 0.64 | 0.0 |
| semio-s-artifact-stdio-semio-cad-member@semio_s_artifact_stdio_semio_cad_member (lib, wasm32-wasip2, prototype) | 30.4 | 30.7 | 0.94 | 0.0 |
| wasmparser@wasmparser (lib, host, prototype) | 27.6 | 0.0 | 0.54 | 0.0 |
| semio-s-artifact-stdio-semio-drawing-snapshot@semio_s_artifact_stdio_semio_drawing_snapshot (lib, wasm32-wasip2, prototype) | 24.7 | 38.2 | 0.78 | 0.0 |
| wit-parser@wit_parser (lib, host, prototype) | 24.7 | 0.0 | 0.34 | 0.0 |

## Top 20 units by peak

| Unit | Peak GiB | Predicted GiB | Wall s |
|---|---|---|---|
| semio-s-artifact-stdio-txt-tests@semio_s_artifact_stdio_txt_tests (lib, wasm32-wasip2, prototype) | 1.64 | 0.69 | 74.9 |
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype) | 1.55 | 1.64 | 114.8 |
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype) | 1.52 | 1.77 | 88.0 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype) | 1.43 | 1.73 | 75.0 |
| semio-s-artifact-stdio-semio-graph-editor@semio_s_artifact_stdio_semio_graph_editor (lib, wasm32-wasip2, prototype) | 1.37 | 1.51 | 44.9 |
| semio-framework-kernel@semio_framework_kernel (lib, wasm32-wasip2, prototype) | 1.28 | 0.00 | 0.0 |
| semio-s-artifact-stdio-semio-presentation-member@semio_s_artifact_stdio_semio_presentation_member (lib, wasm32-wasip2, prototype) | 1.28 | 1.33 | 50.4 |
| semio-s-artifact-stdio-semio-brep-member@semio_s_artifact_stdio_semio_brep_member (lib, wasm32-wasip2, prototype) | 1.23 | 1.41 | 82.8 |
| semio-s-artifact-stdio-semio-model-member@semio_s_artifact_stdio_semio_model_member (lib, wasm32-wasip2, prototype) | 1.19 | 1.38 | 71.9 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype) | 0.98 | 0.63 | 45.4 |
| semio-s-artifact-stdio-semio-cad-member@semio_s_artifact_stdio_semio_cad_member (lib, wasm32-wasip2, prototype) | 0.94 | 1.08 | 30.7 |
| semio-s-artifact-stdio-semio-animation-member@semio_s_artifact_stdio_semio_animation_member (lib, wasm32-wasip2, prototype) | 0.90 | 1.04 | 33.7 |
| semio-s-artifact-stdio-semio-table-member@semio_s_artifact_stdio_semio_table_member (lib, wasm32-wasip2, prototype) | 0.89 | 1.03 | 40.5 |
| semio-framework-manifest-arg-schema@semio_framework_manifest_arg_schema (lib, wasm32-wasip2, prototype) | 0.89 | 0.00 | 0.0 |
| semio-s-artifact-stdio-semio-mesh-member@semio_s_artifact_stdio_semio_mesh_member (lib, wasm32-wasip2, prototype) | 0.88 | 1.01 | 42.6 |
| semio-s-artifact-stdio-semio@semio_s_artifact_stdio_semio (lib, wasm32-wasip2, prototype) | 0.87 | 1.00 | 17.5 |
| semio-s-artifact-stdio-semio-kit-member@semio_s_artifact_stdio_semio_kit_member (lib, wasm32-wasip2, prototype) | 0.87 | 1.00 | 38.5 |
| semio-s-artifact-stdio-semio-video-member@semio_s_artifact_stdio_semio_video_member (lib, wasm32-wasip2, prototype) | 0.85 | 0.98 | 25.4 |
| semio-s-artifact-stdio-semio-audio-member@semio_s_artifact_stdio_semio_audio_member (lib, wasm32-wasip2, prototype) | 0.85 | 0.98 | 26.3 |
| semio-s-artifact-stdio-semio-graph-member@semio_s_artifact_stdio_semio_graph_member (lib, wasm32-wasip2, prototype) | 0.85 | 0.98 | 24.9 |

## Idle windows

| From s | To s | Mean CPU | Cause |
|---|---|---|---|
| 1263.7 | 1321.8 | 41 % | dependency-blocked |
| 1570.5 | 1748.8 | 32 % | dependency-blocked |

## Relink fan-out (L9)

| Library | Components | Mean component unit s | Fan-out cost s |
|---|---|---|---|

## Stage overlap

2 stage(s), 19.9 s of stage time; 0 (0.0 s) started while units still compiled, 2 (19.9 s) after the last unit.

## Cargo diagnostics

| Metric | Value |
|---|---|
| prototype-00 | [native-build] not a compile error: Cargo ended with status 101 only because units waited too long for compiler admission; the build runs again by itself unless something else failed |
| prototype-00 | {"$message_type":"diagnostic","message":"use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency","code":{"code":"deprecated","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-control-contract-0.1.0/../../🏭️construction/🦀️.rs","byte_start":12284,"byte_end":12296,"line_start":96,"line_end":96,"column_start… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-retirement-contract-0.1.0/../../🦀️.rs","byte_start":20716,"byte_end":20733,"line_start":184,"line_end":184,"column_start":104,"column_end":121,"is_primary":true,"text":[{"text":"pub fn record_retirement_work(e… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-receiving-0.1.0/../../🦀️.rs","byte_start":10286,"byte_end":10321,"line_start":79,"line_end":79,"column_start":197,"column_end":232,"is_primary":true,"text":[{"text":" pub fn retire_finished_work_proof(&mut sel… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-receiving-frame-0.1.0/../../🦀️.rs","byte_start":145776,"byte_end":145801,"line_start":681,"line_end":681,"column_start":194,"column_end":219,"is_primary":true,"text":[{"text":"  let sizes=[std::mem::siz… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-clone-source-0.1.0/../../🎟️admission/🧭️projection.rs","byte_start":15885,"byte_end":15911,"line_start":90,"line_end":90,"column_start":287,"column_end":313,"is_primary":true,"text":[{"text":" pub(crate) fn tr… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-decoding-loan-0.1.0/../../../🦀️.rs","byte_start":7820,"byte_end":7854,"line_start":53,"line_end":53,"column_start":102,"column_end":136,"is_primary":true,"text":[{"text":" pub fn resolve_receiving_effec… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-retained-clone-0.1.0/../../🔗️alias/🦀️.rs","byte_start":941,"byte_end":1050,"line_start":4,"line_end":4,"column_start":705,"column_end":814,"is_primary":true,"text":[{"text":"pub trait RetainedAlias:RetireOwne… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-receiver-protocol-0.1.0/🦀️.rs","byte_start":53855,"byte_end":53969,"line_start":332,"line_end":332,"column_start":371,"column_end":485,"is_primary":true,"text":[{"text":" pub fn receive_unarmed<'turn,'s… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-persistent-0.1.0/../../../🌳️roots/../🔗️persistent/🧳️read/🦀️.rs","byte_start":2590,"byte_end":2615,"line_start":19,"line_end":19,"column_start":461,"column_end":486,"is_primary":true,"text":[{"text":" pub fn… |
| prototype-00 | {"$message_type":"diagnostic","message":"unused imports: `NativeFieldMatch`, `NativeRecordKey`, `NativeRecordMatcher`, `NativeSchemaKeySource`, `NativeTreeKind`, `RetainedCloneBinding`, `RetainedCloneProgress`, and `native_close_settle`","code":{"code":"unused_imports","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-owned-0.1.0/../../🌳️value/🔀️variant/🦀… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-factory-0.1.0/../../🦀️.rs","byte_start":12353,"byte_end":12464,"line_start":106,"line_end":106,"column_start":153,"column_end":264,"is_primary":true,"text":[{"text":"    pub fn close_into<'reply>(&mut self,ori… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-paged-0.1.0/../../🎮️append/🦀️.rs","byte_start":17939,"byte_end":17965,"line_start":134,"line_end":134,"column_start":254,"column_end":280,"is_primary":true,"text":[{"text":" fn close_original_step(&mut self,o… |
| prototype-00 | {"$message_type":"diagnostic","message":"use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency","code":{"code":"deprecated","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-control-contract-0.1.0/../../🏭️construction/🦀️.rs","byte_start":12284,"byte_end":12296,"line_start":96,"line_end":96,"column_start… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-retirement-contract-0.1.0/../../🦀️.rs","byte_start":20716,"byte_end":20733,"line_start":184,"line_end":184,"column_start":104,"column_end":121,"is_primary":true,"text":[{"text":"pub fn record_retirement_work(e… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-receiving-0.1.0/../../🦀️.rs","byte_start":10286,"byte_end":10321,"line_start":79,"line_end":79,"column_start":197,"column_end":232,"is_primary":true,"text":[{"text":" pub fn retire_finished_work_proof(&mut sel… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-receiving-frame-0.1.0/../../🦀️.rs","byte_start":145776,"byte_end":145801,"line_start":681,"line_end":681,"column_start":194,"column_end":219,"is_primary":true,"text":[{"text":"  let sizes=[std::mem::siz… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-clone-source-0.1.0/../../🎟️admission/🧭️projection.rs","byte_start":15885,"byte_end":15911,"line_start":90,"line_end":90,"column_start":287,"column_end":313,"is_primary":true,"text":[{"text":" pub(crate) fn tr… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-retained-clone-0.1.0/../../🔗️alias/🦀️.rs","byte_start":941,"byte_end":1050,"line_start":4,"line_end":4,"column_start":705,"column_end":814,"is_primary":true,"text":[{"text":"pub trait RetainedAlias:RetireOwne… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-job-payload-0.1.0/../../🪙️return-escrow/🦀️.rs","byte_start":23967,"byte_end":23992,"line_start":163,"line_end":163,"column_start":699,"column_end":724,"is_primary":true,"text":[{"text":" pub fn birth_demand()->(usi… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-decoding-continuation-0.1.0/../../🦀️.rs","byte_start":17946,"byte_end":17976,"line_start":90,"line_end":90,"column_start":117,"column_end":147,"is_primary":true,"text":[{"text":" pub fn with_terminal_wo… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-job-return-escrow-publication-0.1.0/../../🦀️.rs","byte_start":20469,"byte_end":20493,"line_start":122,"line_end":122,"column_start":111,"column_end":135,"is_primary":true,"text":[{"text":" pub fn handback_demand()->… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-job-return-budget-0.1.0/../../📦️stock/🦀️.rs","byte_start":3394,"byte_end":3419,"line_start":25,"line_end":25,"column_start":293,"column_end":318,"is_primary":true,"text":[{"text":"pub fn original_return_stock_settl… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-decoding-loan-0.1.0/../../../🦀️.rs","byte_start":23174,"byte_end":23208,"line_start":87,"line_end":87,"column_start":321,"column_end":355,"is_primary":true,"text":[{"text":" pub fn with_encoding_receive… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-receiver-protocol-0.1.0/🦀️.rs","byte_start":62185,"byte_end":62219,"line_start":368,"line_end":368,"column_start":94,"column_end":128,"is_primary":true,"text":[{"text":" pub fn poll<P>(&mut self,control… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-persistent-0.1.0/../../../🌳️roots/../🔗️persistent/🧳️read/🦀️.rs","byte_start":2590,"byte_end":2615,"line_start":19,"line_end":19,"column_start":461,"column_end":486,"is_primary":true,"text":[{"text":" pub fn… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-shared-field-0.1.0/../../../../🧳️owned/🪡️field/🦀️.rs","byte_start":21774,"byte_end":21837,"line_start":125,"line_end":125,"column_start":195,"column_end":258,"is_primary":true,"text":[{"text":"  let b… |
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-factory-0.1.0/../../🦀️.rs","byte_start":12353,"byte_end":12464,"line_start":106,"line_end":106,"column_start":153,"column_end":264,"is_primary":true,"text":[{"text":"    pub fn close_into<'reply>(&mut self,ori… |
| prototype-00 | {"$message_type":"diagnostic","message":"unused imports: `NativeFieldMatch`, `NativeRecordKey`, `NativeRecordMatcher`, `NativeSchemaKeySource`, `NativeTreeKind`, `RetainedCloneBinding`, `RetainedCloneProgress`, and `native_close_settle`","code":{"code":"unused_imports","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-value-native-owned-0.1.0/../../🌳️value/🔀️variant/🦀… |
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
| prototype-00 | {"$message_type":"diagnostic","message":"unnecessary qualification","code":{"code":"unused_qualifications","explanation":null},"level":"warning","spans":[{"file_name":"semio-framework-kernel-json-0.1.0/../../🖼️ui/🦀️.rs","byte_start":12668," |
| prototype-00 | [unit-cache] semio_plugin_actor_input_wire: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_actor_input_wire: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00 | [unit-cache] semio_plugin_reactor_wit_bridge: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_reactor_wit_bridge: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00 | semio-build-scheduler: semio_s_artifact_energy_model_snapshot_state (wasm32-wasip2): compiler broker refused admission: [admission-tempfail] waited 120 s in the compiler queue while Cargo holds its unit locks; Cargo ends to free them and `repo cargo` runs the build again, finished units are kept / 120 s in der Compiler-Warteschlange gewartet, während Cargo seine Einheiten-Sperren hält; Cargo endet… |
| prototype-00 | [unit-cache] unit refused beyond its memory grant, offered to the fleet or queued again (round 1) / Einheit über ihrer Speicherzuteilung abgelehnt, der Flotte angeboten oder erneut eingereiht (Runde 1) |
| prototype-00 | [unit-cache] [admission-tempfail] NOT RUN (capacity, retry later): parent memory wait limit reached for semio_s_artifact_energy_model_snapshot_state, not a compile error, after 129 s; retry with more capacity or an eligible worker / NICHT AUSGEFÜHRT (Kapazität, später erneut versuchen): Speicherwartefrist für semio_s_artifact_energy_model_snapshot_state, kein Kompilierfehler, nach 129 s erreicht; … |
| prototype-00 | Caused by: |
| prototype-00 |   process didn't exit successfully: `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/bin/rustc-wrapper-65d07eac5a6a22e7-f03df042 rustc --crate-name semio_s_artifact_energy_model_snapshot_state --edition=2021 '/Users/ueli/.l/3f08/c/9d498d913975/✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧳️state/📦️packages/🦀️rust/../../🦀️.rs' --error-format=json … |
| prototype-00 | warning: build failed, waiting for other jobs to finish... |
| prototype-00 | [unit-cache] semio_s_artifact_stdio_semio_image_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_image_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00 | [unit-cache] semio_s_artifact_stdio_semio_document_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_document_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00 | [unit-cache] semio_s_artifact_stdio_semio_object_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_object_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |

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
| Files hashed | 5283 |
| Body bytes read | 11992280520 |
| Distinct file bytes | 5996140260 |
| Reads per file (max) | 2 |
| Final recheck | not reached |
