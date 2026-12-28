# Native build w4AhH2k

## Summary

| Metric | Value |
|---|---|
| Wall | 4968.7 s |
| Compiled units | 919 |
| Failed units | 0 |
| Unit CPU | 0.59 CPU-h |
| Mean CPU (whole build) | 31.5 % |
| Peak rustc resident (sum) | 1.95 GiB |
| Frozen samples | 243 |
| Peak swap used | 0.72 GiB |

## Phases

| Phase | From s | To s | Mean CPU |
|---|---|---|---|
| head | 0.0 | 67.2 | 27.3 % |
| compile | 67.2 | 4963.7 | 31.5 % |
| tail | 4963.7 | 4968.7 | 22.0 % |

## Passes

| Pass | Profile | Target | Start s | Wall s | Exit | Failed packages |
|---|---|---|---|---|---|---|

## Critical path

| Unit | Unblocked by | Evidence | Ready s | Start s | Wait s | Duration s |
|---|---|---|---|---|---|---|
| semio-framework-value-source-turn@semio_framework_value_source_turn (lib, wasm32-wasip2, prototype+lto-off) | root | root | 126.6 | 126.6 | 0.0 | 0.1 |
| semio-framework-value-control-physical@semio_framework_value_control_physical (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 126.7 | 129.3 | 2.6 | 0.8 |
| semio-framework-value-control-reply@semio_framework_value_control_reply (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 130.0 | 132.7 | 2.7 | 0.1 |
| semio-framework-value-control-contract@semio_framework_value_control_contract (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 132.7 | 135.4 | 2.7 | 1.3 |
| semio-framework-value-clone-selection@semio_framework_value_clone_selection (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 136.3 | 242.8 | 106.5 | 0.1 |
| semio-framework-value-retained-clone@semio_framework_value_retained_clone (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 242.8 | 245.4 | 2.6 | 4.4 |
| semio-framework-value-native-receiving-contract@semio_framework_value_native_receiving_contract (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 246.5 | 278.7 | 32.2 | 0.1 |
| semio-framework-value-native-schema-engine@semio_framework_value_native_schema_engine (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 278.8 | 281.4 | 2.6 | 1.2 |
| semio-framework-value-native-tree-engine@semio_framework_value_native_tree_engine (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 282.2 | 316.4 | 34.3 | 0.2 |
| semio-framework-value-native-owned@semio_framework_value_native_owned (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 316.5 | 319.2 | 2.6 | 2.0 |
| semio-framework-value-native-receiving-original@semio_framework_value_native_receiving_original (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 320.3 | 366.4 | 46.1 | 0.4 |
| semio-framework-pack-json-core@semio_framework_pack_json_core (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 366.7 | 369.4 | 2.7 | 2.2 |
| semio-framework-pack-json@semio_framework_pack_json (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 370.0 | 374.1 | 4.1 | 0.4 |
| semio-s-artifact-stdio-contract-part21@semio_s_artifact_stdio_contract_part21 (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 374.3 | 3322.7 | 2948.4 | 8.3 |
| semio-s-artifact-stdio-contract@semio_s_artifact_stdio_contract (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 3325.0 | 3333.6 | 8.6 | 0.3 |
| semio-s-artifact-stdio-binary-snapshot@semio_s_artifact_stdio_binary_snapshot (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 3333.9 | 3365.5 | 31.6 | 4.9 |
| semio-s-artifact-stdio-binary-schema@semio_s_artifact_stdio_binary_schema (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 3366.9 | 3373.0 | 6.1 | 0.6 |
| semio-s-artifact-stdio-binary-mutations@semio_s_artifact_stdio_binary_mutations (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 3373.3 | 3383.6 | 10.3 | 2.2 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 3384.4 | 3437.8 | 53.4 | 69.9 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 3443.5 | 3510.5 | 67.0 | 44.8 |
| semio-s-artifact-stdio-binary@semio_s_artifact_stdio_binary (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 3515.6 | 3558.1 | 42.5 | 0.3 |
| semio-s-artifact-stdio-deflate-examples@semio_s_artifact_stdio_deflate_examples (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 3558.4 | 4286.1 | 727.7 | 1.3 |
| semio-s-artifact-stdio-deflate-zlib@semio_s_artifact_stdio_deflate_zlib (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4287.2 | 4289.9 | 2.7 | 2.0 |
| semio-s-artifact-stdio-deflate-snapshot@semio_s_artifact_stdio_deflate_snapshot (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4290.6 | 4308.3 | 17.7 | 4.3 |
| semio-s-artifact-stdio-deflate-mutations@semio_s_artifact_stdio_deflate_mutations (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4309.3 | 4370.7 | 61.4 | 8.9 |
| semio-s-artifact-stdio-deflate-schema@semio_s_artifact_stdio_deflate_schema (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4372.0 | 4397.5 | 25.5 | 7.8 |
| semio-s-artifact-stdio-deflate-tests@semio_s_artifact_stdio_deflate_tests (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4399.2 | 4460.9 | 61.8 | 0.6 |
| semio-s-artifact-stdio-deflate@semio_s_artifact_stdio_deflate (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4461.4 | 4500.6 | 39.3 | 0.2 |
| semio-s-artifact-stdio-png-snapshot@semio_s_artifact_stdio_png_snapshot (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4500.8 | 4548.4 | 47.6 | 17.5 |
| semio-s-artifact-stdio-png-schema@semio_s_artifact_stdio_png_schema (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4550.6 | 4601.4 | 50.8 | 1.4 |
| semio-s-artifact-stdio-png-diff@semio_s_artifact_stdio_png_diff (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4602.3 | 4654.1 | 51.7 | 5.5 |
| semio-s-artifact-stdio-png-mutations-io@semio_s_artifact_stdio_png_mutations_io (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4656.7 | 4681.1 | 24.4 | 2.4 |
| semio-s-artifact-stdio-png-mutations-schema@semio_s_artifact_stdio_png_mutations_schema (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4682.8 | 4716.9 | 34.1 | 8.1 |
| semio-s-artifact-stdio-png-mutations-facets@semio_s_artifact_stdio_png_mutations_facets (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4720.9 | 4956.2 | 235.3 | 7.5 |
Dependency evidence: 0 exact, 9518 owner-inferred, 0 missing or ambiguous extern edges, 0 missing build-script links. Owner-inferred links match a unique same-pass output directory and crate name with compatible timing; missing evidence can shorten the path.

Critical path length: 4837.1 s.

## Top 20 units by CPU

| Unit | CPU s | Wall s | Peak GiB | Admission wait s |
|---|---|---|---|---|
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype+lto-off) | 87.1 | 88.9 | 2.01 | 41.5 |
| semio-s-artifact-stdio-txt-tests@semio_s_artifact_stdio_txt_tests (lib, wasm32-wasip2, prototype+lto-off) | 86.1 | 88.2 | 2.01 | 1.2 |
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype+lto-off) | 84.6 | 87.2 | 1.83 | 0.0 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype+lto-off) | 66.9 | 69.9 | 1.75 | 0.0 |
| semio-s-artifact-stdio-gltf-model-snapshot@semio_s_artifact_stdio_gltf_model_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 51.5 | 63.2 | 1.01 | 0.0 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype+lto-off) | 43.4 | 44.8 | 1.16 | 0.0 |
| semio-s-artifact-stdio-dwg-snapshot-document@semio_s_artifact_stdio_dwg_snapshot_document (lib, wasm32-wasip2, prototype+lto-off) | 29.8 | 30.1 | 1.05 | 0.0 |
| semio-plugin-runtime-ops@semio_plugin_runtime_ops (lib, wasm32-wasip2, prototype+lto-off) | 24.7 | 28.5 | 0.61 | 0.0 |
| semio-s-artifact-stdio-dwg-snapshot-objects-entities@semio_s_artifact_stdio_dwg_snapshot_objects_entities (lib, wasm32-wasip2, prototype+lto-off) | 24.6 | 25.6 | 0.82 | 0.0 |
| semio-s-artifact-stdio-dwg-snapshot-objects-styles@semio_s_artifact_stdio_dwg_snapshot_objects_styles (lib, wasm32-wasip2, prototype+lto-off) | 23.5 | 23.6 | 0.74 | 0.0 |
| semio-s-artifact-stdio-semio-brep-snapshot@semio_s_artifact_stdio_semio_brep_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 23.3 | 25.4 | 0.94 | 0.0 |
| semio-s-artifact-stdio-dwg-snapshot-objects-blocks@semio_s_artifact_stdio_dwg_snapshot_objects_blocks (lib, wasm32-wasip2, prototype+lto-off) | 22.4 | 22.5 | 0.77 | 0.0 |
| wit-parser@wit_parser (lib, host, prototype+lto-off) | 22.1 | 27.6 | 0.35 | 0.0 |
| semio-framework-kernel@semio_framework_kernel (lib, wasm32-wasip2, prototype+lto-off) | 21.4 | 24.8 | 1.21 | 0.0 |
| semio-s-artifact-stdio-dwg-snapshot-objects-tables@semio_s_artifact_stdio_dwg_snapshot_objects_tables (lib, wasm32-wasip2, prototype+lto-off) | 21.2 | 21.3 | 0.80 | 0.0 |
| semio-plugin-job-receiving@semio_plugin_job_receiving (lib, wasm32-wasip2, prototype+lto-off) | 21.1 | 22.8 | 0.60 | 0.0 |
| semio-s-artifact-cad-cad-model@semio_s_artifact_cad_cad_model (lib, wasm32-wasip2, prototype+lto-off) | 20.9 | 22.2 | 0.85 | 0.0 |
| semio-s-artifact-stdio-semio-presentation-snapshot@semio_s_artifact_stdio_semio_presentation_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 19.0 | 20.0 | 0.72 | 0.0 |
| semio-framework-manifest-arg-schema@semio_framework_manifest_arg_schema (lib, wasm32-wasip2, prototype+lto-off) | 17.4 | 20.9 | 0.82 | 0.0 |
| semio-s-artifact-stdio-png-snapshot@semio_s_artifact_stdio_png_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 17.1 | 17.5 | 0.73 | 0.0 |

## Top 20 units by peak

| Unit | Peak GiB | Predicted GiB | Wall s |
|---|---|---|---|
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype+lto-off) | 2.01 | 2.32 | 88.9 |
| semio-s-artifact-stdio-txt-tests@semio_s_artifact_stdio_txt_tests (lib, wasm32-wasip2, prototype+lto-off) | 2.01 | 2.30 | 88.2 |
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype+lto-off) | 1.83 | 1.94 | 87.2 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype+lto-off) | 1.75 | 1.94 | 69.9 |
| semio-framework-kernel@semio_framework_kernel (lib, wasm32-wasip2, prototype+lto-off) | 1.21 | 1.47 | 24.8 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype+lto-off) | 1.16 | 1.34 | 44.8 |
| semio-s-artifact-stdio-dwg-snapshot-document@semio_s_artifact_stdio_dwg_snapshot_document (lib, wasm32-wasip2, prototype+lto-off) | 1.05 | 1.26 | 30.1 |
| semio-s-artifact-stdio-gltf-model-snapshot@semio_s_artifact_stdio_gltf_model_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 1.01 | 1.48 | 63.2 |
| semio-s-artifact-stdio-semio-brep-snapshot@semio_s_artifact_stdio_semio_brep_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 0.94 | 1.11 | 25.4 |
| semio-s-artifact-cad-cad-model@semio_s_artifact_cad_cad_model (lib, wasm32-wasip2, prototype+lto-off) | 0.85 | 0.71 | 22.2 |
| semio-s-artifact-stdio-dwg-snapshot-objects-entities@semio_s_artifact_stdio_dwg_snapshot_objects_entities (lib, wasm32-wasip2, prototype+lto-off) | 0.82 | 1.06 | 25.6 |
| semio-framework-manifest-arg-schema@semio_framework_manifest_arg_schema (lib, wasm32-wasip2, prototype+lto-off) | 0.82 | 1.02 | 20.9 |
| semio-framework-manifest-arg-schema@semio_framework_manifest_arg_schema (lib, host, prototype+lto-off) | 0.81 | 0.96 | 6.9 |
| semio-s-artifact-stdio-dwg-snapshot-objects-tables@semio_s_artifact_stdio_dwg_snapshot_objects_tables (lib, wasm32-wasip2, prototype+lto-off) | 0.80 | 0.98 | 21.3 |
| semio-s-artifact-stdio-semio-drawing-snapshot@semio_s_artifact_stdio_semio_drawing_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 0.79 | 0.90 | 17.0 |
| semio-s-artifact-stdio-dwg-snapshot-objects-blocks@semio_s_artifact_stdio_dwg_snapshot_objects_blocks (lib, wasm32-wasip2, prototype+lto-off) | 0.77 | 0.94 | 22.5 |
| semio-s-artifact-stdio-semio-model-snapshot@semio_s_artifact_stdio_semio_model_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 0.75 | 0.86 | 14.9 |
| semio-s-artifact-stdio-dwg-snapshot-objects-styles@semio_s_artifact_stdio_dwg_snapshot_objects_styles (lib, wasm32-wasip2, prototype+lto-off) | 0.74 | 1.01 | 23.6 |
| semio-s-artifact-stdio-png-snapshot@semio_s_artifact_stdio_png_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 0.73 | 0.86 | 17.5 |
| semio-framework-3d@semio_framework_3d (lib, wasm32-wasip2, prototype+lto-off) | 0.72 | 0.83 | 10.1 |

## Idle windows

| From s | To s | Mean CPU | Cause |
|---|---|---|---|
| 3.9 | 111.9 | 24 % | dependency-blocked |
| 137.9 | 181.9 | 25 % | dependency-blocked |
| 185.9 | 248.0 | 22 % | dependency-blocked |
| 252.0 | 362.1 | 29 % | dependency-blocked |
| 444.1 | 522.2 | 34 % | dependency-blocked |
| 544.2 | 723.8 | 27 % | dependency-blocked |
| 727.8 | 779.9 | 32 % | dependency-blocked |
| 807.9 | 1090.3 | 26 % | dependency-blocked |
| 1130.4 | 1166.4 | 26 % | dependency-blocked |
| 1174.5 | 1835.1 | 25 % | dependency-blocked |
| 1839.1 | 1869.5 | 26 % | dependency-blocked |
| 1873.5 | 2015.6 | 29 % | dependency-blocked |
| 2019.6 | 2139.8 | 32 % | dependency-blocked |
| 2143.8 | 2183.8 | 43 % | dependency-blocked |
| 2235.9 | 2350.0 | 30 % | dependency-blocked |
| 2370.0 | 2438.1 | 25 % | dependency-blocked |
| 2450.1 | 2588.2 | 33 % | dependency-blocked |
| 2592.2 | 2734.3 | 31 % | dependency-blocked |
| 2738.3 | 2866.4 | 23 % | dependency-blocked |
| 2882.4 | 2960.6 | 34 % | dependency-blocked |
| 2968.6 | 3168.8 | 27 % | memory-blocked |
| 3172.8 | 3491.3 | 24 % | dependency-blocked |
| 3495.3 | 3535.3 | 26 % | memory-blocked |
| 3575.4 | 3633.4 | 31 % | dependency-blocked |
| 3643.4 | 3798.0 | 32 % | dependency-blocked |
| 3802.0 | 3886.0 | 30 % | dependency-blocked |
| 3896.0 | 3990.1 | 28 % | dependency-blocked |
| 3994.1 | 4032.1 | 36 % | memory-blocked |
| 4060.1 | 4390.4 | 29 % | dependency-blocked |
| 4394.4 | 4502.5 | 33 % | dependency-blocked |
| 4506.5 | 4574.5 | 33 % | dependency-blocked |
| 4592.5 | 4654.6 | 35 % | dependency-blocked |
| 4658.6 | 4688.6 | 41 % | dependency-blocked |
| 4782.7 | 4966.9 | 36 % | dependency-blocked |

## Relink fan-out (L9)

| Library | Components | Mean component unit s | Fan-out cost s |
|---|---|---|---|

## Stage overlap

0 stage(s), 0.0 s of stage time; 0 (0.0 s) started while units still compiled, 0 (0.0 s) after the last unit.

## Execution failure

| Metric | Value |
|---|---|
| Reason | No space left on device for the admitted native build reserve (2040 MiB free, 2048 MiB required) |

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
