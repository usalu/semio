# Native build wXc3BeR

## Summary

| Metric | Value |
|---|---|
| Wall | 3239.8 s |
| Compiled units | 1163 |
| Failed units | 0 |
| Unit CPU | 0.98 CPU-h |
| Mean CPU (whole build) | 31.3 % |
| Peak rustc resident (sum) | 3.52 GiB |
| Frozen samples | 632 |
| Peak swap used | 2.38 GiB |

## Phases

| Phase | From s | To s | Mean CPU |
|---|---|---|---|
| head | 0.0 | 28.8 | 28.4 % |
| compile | 28.8 | 3239.0 | 31.4 % |
| tail | 3239.0 | 3239.8 | 18.6 % |

## Passes

| Pass | Profile | Target | Start s | Wall s | Exit | Failed packages |
|---|---|---|---|---|---|---|

## Critical path

| Unit | Unblocked by | Evidence | Ready s | Start s | Wait s | Duration s |
|---|---|---|---|---|---|---|
| semio-framework-value-source-turn@semio_framework_value_source_turn (lib, host, prototype) | root | root | 64.8 | 64.8 | 0.0 | 0.0 |
| semio-framework-value-control-physical@semio_framework_value_control_physical (lib, host, prototype) | rmeta | owner-inferred | 64.8 | 65.1 | 0.3 | 0.0 |
| semio-framework-value-control-reply@semio_framework_value_control_reply (lib, host, prototype) | rmeta | owner-inferred | 65.1 | 66.3 | 1.2 | 0.0 |
| semio-framework-value-control-contract@semio_framework_value_control_contract (lib, host, prototype) | rmeta | owner-inferred | 66.3 | 66.6 | 0.3 | 0.0 |
| semio-framework-value-clone-selection@semio_framework_value_clone_selection (lib, host, prototype) | rmeta | owner-inferred | 66.6 | 80.5 | 13.9 | 0.0 |
| semio-framework-value-retained-clone@semio_framework_value_retained_clone (lib, host, prototype) | rmeta | owner-inferred | 80.5 | 81.5 | 1.0 | 0.0 |
| semio-framework-value-native-receiving-contract@semio_framework_value_native_receiving_contract (lib, host, prototype) | rmeta | owner-inferred | 81.5 | 90.4 | 8.8 | 0.0 |
| semio-framework-value-native-schema-engine@semio_framework_value_native_schema_engine (lib, host, prototype) | rmeta | owner-inferred | 90.4 | 90.7 | 0.3 | 0.0 |
| semio-framework-value-native-tree-engine@semio_framework_value_native_tree_engine (lib, host, prototype) | rmeta | owner-inferred | 90.7 | 95.0 | 4.3 | 0.0 |
| semio-framework-value-native-owned@semio_framework_value_native_owned (lib, host, prototype) | rmeta | owner-inferred | 95.0 | 95.4 | 0.4 | 0.0 |
| semio-s-artifact-energy-model-native-derive@semio_s_artifact_energy_model_native_derive (proc-macro, host, prototype) | full | owner-inferred | 95.4 | 897.4 | 802.0 | 0.0 |
| semio-s-artifact-energy-model-mut-ideal-loads-limits@semio_s_artifact_energy_model_mut_ideal_loads_limits (lib, wasm32-wasip2, prototype) | full | owner-inferred | 897.4 | 1567.6 | 670.2 | 1.2 |
| semio-s-artifact-energy-model-mutations@semio_s_artifact_energy_model_mutations (lib, wasm32-wasip2, prototype) | rmeta | owner-inferred | 1568.3 | 1584.8 | 16.5 | 370.0 |
| semio-s-artifact-energy-model-initialization@semio_s_artifact_energy_model_initialization (lib, wasm32-wasip2, prototype) | rmeta | owner-inferred | 1663.0 | 3029.0 | 1366.0 | 1.4 |
| semio-s-artifact-energy-model-viewer@semio_s_artifact_energy_model_viewer (lib, wasm32-wasip2, prototype) | rmeta | owner-inferred | 3029.6 | 3086.8 | 57.2 | 23.1 |
| semio-hub-energy@semio_hub_energy (lib, wasm32-wasip2, prototype) | rmeta | owner-inferred | 3089.5 | 3110.6 | 21.1 | 128.4 |
Dependency evidence: 0 exact, 13572 owner-inferred, 0 missing or ambiguous extern edges, 0 missing build-script links. Owner-inferred links match a unique same-pass output directory and crate name with compatible timing; missing evidence can shorten the path.

Critical path length: 3174.2 s.

## Top 20 units by CPU

| Unit | CPU s | Wall s | Peak GiB | Admission wait s |
|---|---|---|---|---|
| semio-s-artifact-energy-model-mutations@semio_s_artifact_energy_model_mutations (lib, wasm32-wasip2, prototype) | 363.8 | 370.0 | 3.91 | 0.0 |
| semio-hub-energy@semio_hub_energy (lib, wasm32-wasip2, prototype) | 123.4 | 128.4 | 2.90 | 0.0 |
| semio-s-artifact-energy-model-snapshot@semio_s_artifact_energy_model_snapshot (lib, wasm32-wasip2, prototype) | 107.4 | 113.7 | 2.09 | 0.0 |
| semio-s-artifact-energy-model-snapshot-state@semio_s_artifact_energy_model_snapshot_state (lib, wasm32-wasip2, prototype) | 80.8 | 81.2 | 2.66 | 0.0 |
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype) | 66.0 | 66.6 | 1.63 | 0.0 |
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype) | 63.2 | 63.9 | 1.59 | 0.0 |
| semio-s-artifact-stdio-txt-tests@semio_s_artifact_stdio_txt_tests (lib, wasm32-wasip2, prototype) | 61.1 | 62.1 | 1.64 | 0.0 |
| semio-s-artifact-stdio-semio-document-member@semio_s_artifact_stdio_semio_document_member (lib, wasm32-wasip2, prototype) | 58.9 | 72.8 | 0.88 | 0.0 |
| semio-s-artifact-stdio-semio-presentation-member@semio_s_artifact_stdio_semio_presentation_member (lib, wasm32-wasip2, prototype) | 55.5 | 61.1 | 1.22 | 0.0 |
| semio-s-artifact-stdio-semio-graph-editor@semio_s_artifact_stdio_semio_graph_editor (lib, wasm32-wasip2, prototype) | 53.2 | 62.7 | 1.39 | 0.0 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype) | 48.7 | 49.8 | 1.50 | 0.0 |
| semio-s-artifact-stdio-semio-brep-member@semio_s_artifact_stdio_semio_brep_member (lib, wasm32-wasip2, prototype) | 48.0 | 49.1 | 1.11 | 0.0 |
| semio-s-artifact-stdio-semio-table-member@semio_s_artifact_stdio_semio_table_member (lib, wasm32-wasip2, prototype) | 47.0 | 49.9 | 0.90 | 0.0 |
| semio-s-artifact-stdio-semio-model-member@semio_s_artifact_stdio_semio_model_member (lib, wasm32-wasip2, prototype) | 46.6 | 47.4 | 1.20 | 0.0 |
| semio-s-artifact-stdio-semio-cad-member@semio_s_artifact_stdio_semio_cad_member (lib, wasm32-wasip2, prototype) | 33.7 | 36.8 | 0.94 | 0.0 |
| semio-s-artifact-stdio-semio-animation-member@semio_s_artifact_stdio_semio_animation_member (lib, wasm32-wasip2, prototype) | 32.1 | 32.6 | 0.85 | 0.0 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype) | 31.0 | 31.1 | 1.04 | 0.0 |
| semio-s-artifact-stdio-semio-object-member@semio_s_artifact_stdio_semio_object_member (lib, wasm32-wasip2, prototype) | 30.0 | 35.4 | 0.71 | 0.0 |
| semio-s-artifact-stdio-semio-kit-member@semio_s_artifact_stdio_semio_kit_member (lib, wasm32-wasip2, prototype) | 29.4 | 30.4 | 0.87 | 0.0 |
| semio-s-artifact-energy-model-editor@semio_s_artifact_energy_model_editor (lib, wasm32-wasip2, prototype) | 29.2 | 30.1 | 1.21 | 0.0 |

## Top 20 units by peak

| Unit | Peak GiB | Predicted GiB | Wall s |
|---|---|---|---|
| semio-s-artifact-energy-model-mutations@semio_s_artifact_energy_model_mutations (lib, wasm32-wasip2, prototype) | 3.91 | 0.62 | 370.0 |
| semio-hub-energy@semio_hub_energy (lib, wasm32-wasip2, prototype) | 2.90 | 0.60 | 128.4 |
| semio-s-artifact-energy-model-snapshot-state@semio_s_artifact_energy_model_snapshot_state (lib, wasm32-wasip2, prototype) | 2.66 | 3.28 | 81.2 |
| semio-s-artifact-energy-model-snapshot@semio_s_artifact_energy_model_snapshot (lib, wasm32-wasip2, prototype) | 2.09 | 2.31 | 113.7 |
| semio-s-artifact-stdio-txt-tests@semio_s_artifact_stdio_txt_tests (lib, wasm32-wasip2, prototype) | 1.64 | 1.88 | 62.1 |
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype) | 1.63 | 1.86 | 66.6 |
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype) | 1.59 | 1.78 | 63.9 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype) | 1.50 | 1.73 | 49.8 |
| semio-s-artifact-stdio-semio-graph-editor@semio_s_artifact_stdio_semio_graph_editor (lib, wasm32-wasip2, prototype) | 1.39 | 1.59 | 62.7 |
| semio-framework-kernel@semio_framework_kernel (lib, wasm32-wasip2, prototype) | 1.27 | 0.00 | 0.0 |
| semio-s-artifact-energy-model-diff@semio_s_artifact_energy_model_diff (lib, wasm32-wasip2, prototype) | 1.25 | 1.44 | 27.0 |
| semio-s-artifact-stdio-semio-presentation-member@semio_s_artifact_stdio_semio_presentation_member (lib, wasm32-wasip2, prototype) | 1.22 | 1.47 | 61.1 |
| semio-s-artifact-energy-model-editor@semio_s_artifact_energy_model_editor (lib, wasm32-wasip2, prototype) | 1.21 | 0.67 | 30.1 |
| semio-s-artifact-stdio-semio-model-member@semio_s_artifact_stdio_semio_model_member (lib, wasm32-wasip2, prototype) | 1.20 | 1.38 | 47.4 |
| semio-s-artifact-energy-model-viewer@semio_s_artifact_energy_model_viewer (lib, wasm32-wasip2, prototype) | 1.11 | 1.34 | 23.1 |
| semio-s-artifact-stdio-semio-brep-member@semio_s_artifact_stdio_semio_brep_member (lib, wasm32-wasip2, prototype) | 1.11 | 1.41 | 49.1 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype) | 1.04 | 1.20 | 31.1 |
| semio-s-artifact-stdio-semio-cad-member@semio_s_artifact_stdio_semio_cad_member (lib, wasm32-wasip2, prototype) | 0.94 | 1.08 | 36.8 |
| semio-s-artifact-stdio-semio-table-member@semio_s_artifact_stdio_semio_table_member (lib, wasm32-wasip2, prototype) | 0.90 | 1.03 | 49.9 |
| semio-s-artifact-stdio-semio-brep-snapshot@semio_s_artifact_stdio_semio_brep_snapshot (lib, wasm32-wasip2, prototype) | 0.90 | 1.08 | 15.5 |

## Idle windows

| From s | To s | Mean CPU | Cause |
|---|---|---|---|
| 3.6 | 300.3 | 27 % | dependency-blocked |
| 314.3 | 692.5 | 23 % | memory-blocked |
| 696.5 | 728.6 | 36 % | memory-blocked |
| 762.6 | 1201.0 | 25 % | dependency-blocked |
| 1205.0 | 1249.1 | 23 % | dependency-blocked |
| 1267.1 | 1301.1 | 33 % | dependency-blocked |
| 1305.1 | 1489.2 | 25 % | dependency-blocked |
| 1493.2 | 1573.3 | 28 % | dependency-blocked |
| 1577.3 | 1986.7 | 24 % | memory-blocked |
| 2020.7 | 2076.7 | 37 % | dependency-blocked |
| 2146.8 | 2483.0 | 28 % | dependency-blocked |
| 2517.0 | 2709.1 | 31 % | dependency-blocked |
| 2851.4 | 3151.7 | 28 % | dependency-blocked |
| 3155.7 | 3239.8 | 25 % | memory-blocked |

## Relink fan-out (L9)

| Library | Components | Mean component unit s | Fan-out cost s |
|---|---|---|---|

## Stage overlap

0 stage(s), 0.0 s of stage time; 0 (0.0 s) started while units still compiled, 0 (0.0 s) after the last unit.

## Execution failure

| Metric | Value |
|---|---|
| Reason | No space left on device for the admitted native build reserve (1002 MiB free, 1024 MiB required) |

## Cargo errors

| Metric | Value |
|---|---|
| prototype-00 | error: could not compile `semio-hub-energy` (lib); 1 warning emitted |
| prototype-00 | Caused by: |
| prototype-00 |   process didn't exit successfully: `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/bin/rustc-wrapper-65d07eac5a6a22e7-f03df042 rustc --crate-name semio_hub_energy --edition=2021 '🧩️compositions/🔋️energy/📦️packages/🦀️rust/🦀️.rs' --error-format=json --json=diagnostic-rendered-ansi,artifacts,future-incompat --crate-type lib --emit=dep-info,metadata,link -Z embed-metadata=no -C opt-level=s -C linker-plugi… |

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
| Files hashed | 0 |
| Body bytes read | 0 |
| Distinct file bytes | 0 |
| Reads per file (max) | 0 |
| Final recheck | not reached |
