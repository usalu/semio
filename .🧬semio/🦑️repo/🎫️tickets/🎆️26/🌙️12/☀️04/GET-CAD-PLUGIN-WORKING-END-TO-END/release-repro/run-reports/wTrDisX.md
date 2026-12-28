# Native build wTrDisX

## Summary

| Metric | Value |
|---|---|
| Wall | 6622.8 s |
| Compiled units | 1135 |
| Failed units | 0 |
| Unit CPU | 1.21 CPU-h |
| Mean CPU (whole build) | 43.9 % |
| Peak rustc resident (sum) | 2.09 GiB |
| Frozen samples | 740 |
| Peak swap used | 1.01 GiB |

## Phases

| Phase | From s | To s | Mean CPU |
|---|---|---|---|
| head | 0.0 | 46.9 | 51.3 % |
| compile | 46.9 | 6613.5 | 43.8 % |
| tail | 6613.5 | 6622.8 | 63.6 % |

## Passes

| Pass | Profile | Target | Start s | Wall s | Exit | Failed packages |
|---|---|---|---|---|---|---|
| prototype-00-lean | prototype | wasm32-wasip2 | 42.3 | 6573.1 | 0 | - |

## Critical path

| Unit | Unblocked by | Evidence | Ready s | Start s | Wait s | Duration s |
|---|---|---|---|---|---|---|
| unicode-ident@unicode_ident (lib, host, prototype+lto-off) | root | root | 49.8 | 49.8 | 0.0 | 0.1 |
| proc-macro2@proc_macro2 (lib, host, prototype+lto-off) | rmeta | owner-inferred | 49.9 | 52.3 | 2.4 | 1.3 |
| quote@quote (lib, host, prototype+lto-off) | rmeta | owner-inferred | 53.1 | 54.3 | 1.2 | 0.2 |
| syn@syn (lib, host, prototype+lto-off) | rmeta | owner-inferred | 54.4 | 55.1 | 0.7 | 2.4 |
| semio-framework-dsl-record-derive@semio_framework_dsl_record_derive (proc-macro, host, prototype+lto-off) | full | owner-inferred | 57.5 | 668.2 | 610.7 | 0.0 |
| semio-framework-graph-manifest@semio_framework_graph_manifest (lib, wasm32-wasip2, prototype+lto-off) | full | owner-inferred | 668.2 | 3122.3 | 2454.1 | 6.4 |
| semio-framework-graph-dsl@semio_framework_graph_dsl (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 3123.9 | 3933.5 | 809.6 | 1.9 |
| semio-s-artifact-cad-cad-inferences@semio_s_artifact_cad_cad_inferences (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 3934.0 | 4004.0 | 70.0 | 7.8 |
| semio-s-artifact-cad-cad-config@semio_s_artifact_cad_cad_config (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4007.0 | 4967.1 | 960.1 | 8.1 |
| semio-s-artifact-cad-cad-presence@semio_s_artifact_cad_cad_presence (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 4968.5 | 5921.6 | 953.1 | 7.9 |
| semio-s-artifact-cad-cad-editor@semio_s_artifact_cad_cad_editor (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 5923.5 | 5965.7 | 42.2 | 58.8 |
| semio-s-artifact-cad-cad@semio_s_artifact_cad_cad (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 5970.8 | 6330.8 | 360.1 | 4.6 |
| semio-hub-cad@semio_hub_cad (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 6335.4 | 6336.0 | 0.6 | 85.3 |
| semio-hub-cad-component@semio_hub_cad_component (cdylib, wasm32-wasip2, prototype+lto-off) | full | owner-inferred | 6421.2 | 6425.7 | 4.5 | 187.8 |
Dependency evidence: 0 exact, 13249 owner-inferred, 0 missing or ambiguous extern edges, 0 missing build-script links. Owner-inferred links match a unique same-pass output directory and crate name with compatible timing; missing evidence can shorten the path.

Critical path length: 6563.7 s.

## Top 20 units by CPU

| Unit | CPU s | Wall s | Peak GiB | Admission wait s |
|---|---|---|---|---|
| semio-hub-cad-component@semio_hub_cad_component (cdylib, wasm32-wasip2, prototype+lto-off) | 146.2 | 187.8 | 2.27 | 3.0 |
| semio-hub-cad-viewer-app@semio_hub_cad_viewer_app (lib, wasm32-wasip2, prototype+lto-off) | 105.4 | 118.5 | 2.18 | 65.3 |
| semio-hub-cad-editor-app@semio_hub_cad_editor_app (lib, wasm32-wasip2, prototype+lto-off) | 104.8 | 115.1 | 1.66 | 0.0 |
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype+lto-off) | 95.9 | 109.9 | 2.04 | 38.3 |
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype+lto-off) | 94.7 | 106.4 | 1.69 | 0.0 |
| semio-s-artifact-stdio-txt-tests@semio_s_artifact_stdio_txt_tests (lib, wasm32-wasip2, prototype+lto-off) | 90.6 | 98.3 | 1.98 | 7.4 |
| semio-hub-cad@semio_hub_cad (lib, wasm32-wasip2, prototype+lto-off) | 77.8 | 85.3 | 1.81 | 0.0 |
| semio-s-artifact-stdio-semio-presentation-member@semio_s_artifact_stdio_semio_presentation_member (lib, wasm32-wasip2, prototype+lto-off) | 71.3 | 76.0 | 1.25 | 0.0 |
| semio-s-artifact-stdio-semio-brep-member@semio_s_artifact_stdio_semio_brep_member (lib, wasm32-wasip2, prototype+lto-off) | 70.3 | 77.1 | 1.45 | 0.0 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype+lto-off) | 67.9 | 73.2 | 1.71 | 0.0 |
| semio-s-artifact-stdio-semio-model-member@semio_s_artifact_stdio_semio_model_member (lib, wasm32-wasip2, prototype+lto-off) | 66.3 | 69.5 | 1.39 | 0.0 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype+lto-off) | 63.4 | 84.4 | 1.00 | 0.0 |
| semio-s-artifact-stdio-semio-graph-editor@semio_s_artifact_stdio_semio_graph_editor (lib, wasm32-wasip2, prototype+lto-off) | 59.3 | 65.2 | 1.41 | 8.0 |
| semio-s-artifact-stdio-semio-document-member@semio_s_artifact_stdio_semio_document_member (lib, wasm32-wasip2, prototype+lto-off) | 54.1 | 56.9 | 1.06 | 0.0 |
| semio-s-artifact-cad-cad-editor@semio_s_artifact_cad_cad_editor (lib, wasm32-wasip2, prototype+lto-off) | 52.0 | 58.8 | 1.40 | 1.3 |
| semio-s-artifact-stdio-semio-table-member@semio_s_artifact_stdio_semio_table_member (lib, wasm32-wasip2, prototype+lto-off) | 47.0 | 52.5 | 1.00 | 0.0 |
| semio-s-artifact-stdio-semio-animation-member@semio_s_artifact_stdio_semio_animation_member (lib, wasm32-wasip2, prototype+lto-off) | 46.6 | 50.2 | 0.95 | 0.0 |
| semio-s-artifact-stdio-semio-cad-member@semio_s_artifact_stdio_semio_cad_member (lib, wasm32-wasip2, prototype+lto-off) | 46.5 | 50.2 | 1.08 | 0.0 |
| semio-s-artifact-stdio-gltf-model-snapshot@semio_s_artifact_stdio_gltf_model_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 44.4 | 48.2 | 1.28 | 0.0 |
| semio-s-artifact-stdio-semio-kit-member@semio_s_artifact_stdio_semio_kit_member (lib, wasm32-wasip2, prototype+lto-off) | 41.4 | 44.2 | 0.97 | 0.0 |

## Top 20 units by peak

| Unit | Peak GiB | Predicted GiB | Wall s |
|---|---|---|---|
| semio-hub-cad-component@semio_hub_cad_component (cdylib, wasm32-wasip2, prototype+lto-off) | 2.27 | 3.88 | 187.8 |
| semio-hub-cad-viewer-app@semio_hub_cad_viewer_app (lib, wasm32-wasip2, prototype+lto-off) | 2.18 | 2.24 | 118.5 |
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype+lto-off) | 2.04 | 2.12 | 109.9 |
| semio-s-artifact-stdio-txt-tests@semio_s_artifact_stdio_txt_tests (lib, wasm32-wasip2, prototype+lto-off) | 1.98 | 2.30 | 98.3 |
| semio-hub-cad@semio_hub_cad (lib, wasm32-wasip2, prototype+lto-off) | 1.81 | 1.89 | 85.3 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype+lto-off) | 1.71 | 1.79 | 73.2 |
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype+lto-off) | 1.69 | 1.92 | 106.4 |
| semio-hub-cad-editor-app@semio_hub_cad_editor_app (lib, wasm32-wasip2, prototype+lto-off) | 1.66 | 1.78 | 115.1 |
| semio-s-artifact-stdio-semio-brep-member@semio_s_artifact_stdio_semio_brep_member (lib, wasm32-wasip2, prototype+lto-off) | 1.45 | 1.66 | 77.1 |
| semio-s-artifact-stdio-semio-graph-editor@semio_s_artifact_stdio_semio_graph_editor (lib, wasm32-wasip2, prototype+lto-off) | 1.41 | 1.66 | 65.2 |
| semio-s-artifact-cad-cad-editor@semio_s_artifact_cad_cad_editor (lib, wasm32-wasip2, prototype+lto-off) | 1.40 | 1.79 | 58.8 |
| semio-s-artifact-stdio-semio-model-member@semio_s_artifact_stdio_semio_model_member (lib, wasm32-wasip2, prototype+lto-off) | 1.39 | 1.61 | 69.5 |
| semio-s-artifact-stdio-gltf-model-snapshot@semio_s_artifact_stdio_gltf_model_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 1.28 | 1.46 | 48.2 |
| semio-framework-kernel@semio_framework_kernel (lib, wasm32-wasip2, prototype+lto-off) | 1.28 | 1.45 | 19.5 |
| semio-s-artifact-stdio-semio-presentation-member@semio_s_artifact_stdio_semio_presentation_member (lib, wasm32-wasip2, prototype+lto-off) | 1.25 | 1.65 | 76.0 |
| semio-s-artifact-stdio-semio-cad-member@semio_s_artifact_stdio_semio_cad_member (lib, wasm32-wasip2, prototype+lto-off) | 1.08 | 1.24 | 50.2 |
| semio-s-artifact-stdio-semio-document-member@semio_s_artifact_stdio_semio_document_member (lib, wasm32-wasip2, prototype+lto-off) | 1.06 | 1.22 | 56.9 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype+lto-off) | 1.00 | 1.34 | 84.4 |
| semio-s-artifact-stdio-semio-table-member@semio_s_artifact_stdio_semio_table_member (lib, wasm32-wasip2, prototype+lto-off) | 1.00 | 1.15 | 52.5 |
| semio-s-artifact-stdio-dwg-snapshot-document@semio_s_artifact_stdio_dwg_snapshot_document (lib, wasm32-wasip2, prototype+lto-off) | 0.97 | 1.27 | 36.2 |

## Idle windows

| From s | To s | Mean CPU | Cause |
|---|---|---|---|
| 25.1 | 139.7 | 38 % | dependency-blocked |
| 143.7 | 265.8 | 35 % | dependency-blocked |
| 269.8 | 632.1 | 31 % | dependency-blocked |
| 664.1 | 708.1 | 37 % | dependency-blocked |
| 742.1 | 778.2 | 46 % | dependency-blocked |
| 964.9 | 1013.0 | 45 % | dependency-blocked |
| 1019.0 | 1053.0 | 52 % | dependency-blocked |
| 1107.0 | 1143.0 | 44 % | dependency-blocked |
| 1155.1 | 1197.1 | 45 % | dependency-blocked |
| 1207.1 | 1239.1 | 45 % | dependency-blocked |
| 1247.1 | 1315.8 | 41 % | dependency-blocked |
| 1351.8 | 1431.9 | 35 % | dependency-blocked |
| 1435.9 | 1501.9 | 46 % | dependency-blocked |
| 1505.9 | 1540.0 | 48 % | dependency-blocked |
| 1618.0 | 1652.1 | 47 % | dependency-blocked |
| 1730.1 | 1760.1 | 32 % | memory-blocked |
| 1782.1 | 1834.2 | 44 % | memory-blocked |
| 1864.6 | 1900.6 | 41 % | memory-blocked |
| 1962.7 | 2005.3 | 47 % | dependency-blocked |
| 2019.3 | 2083.5 | 22 % | dependency-blocked |
| 2125.5 | 2215.6 | 19 % | dependency-blocked |
| 2281.6 | 2347.7 | 19 % | memory-blocked |
| 2529.9 | 2577.9 | 37 % | dependency-blocked |
| 2794.3 | 2852.3 | 36 % | memory-blocked |
| 2864.3 | 2946.4 | 40 % | dependency-blocked |
| 3044.5 | 3080.5 | 39 % | dependency-blocked |
| 3084.5 | 3134.5 | 40 % | dependency-blocked |
| 3138.5 | 3204.6 | 37 % | dependency-blocked |
| 3230.6 | 3292.7 | 36 % | dependency-blocked |
| 3308.7 | 3382.7 | 42 % | dependency-blocked |
| 3445.1 | 3477.2 | 41 % | dependency-blocked |
| 3481.2 | 3579.3 | 44 % | dependency-blocked |
| 3609.5 | 3669.8 | 42 % | memory-blocked |
| 3673.8 | 3734.2 | 40 % | dependency-blocked |
| 3762.2 | 3812.2 | 43 % | dependency-blocked |
| 3838.2 | 3872.3 | 42 % | dependency-blocked |
| 4078.4 | 4120.4 | 47 % | dependency-blocked |
| 4224.6 | 4416.8 | 37 % | dependency-blocked |
| 4432.8 | 4522.9 | 35 % | dependency-blocked |
| 4526.8 | 4638.9 | 42 % | dependency-blocked |
| 4642.9 | 4719.0 | 37 % | dependency-blocked |
| 4745.0 | 4777.0 | 39 % | dependency-blocked |
| 4781.0 | 4821.1 | 40 % | dependency-blocked |
| 4825.1 | 4897.2 | 49 % | dependency-blocked |
| 5015.4 | 5117.5 | 40 % | dependency-blocked |
| 5137.5 | 5235.6 | 40 % | memory-blocked |
| 5239.6 | 5335.8 | 44 % | dependency-blocked |
| 5339.8 | 5461.9 | 41 % | dependency-blocked |
| 5506.0 | 5560.0 | 51 % | dependency-blocked |
| 5564.0 | 5666.1 | 40 % | memory-blocked |
| 5800.2 | 5830.2 | 35 % | dependency-blocked |
| 5872.2 | 5924.3 | 36 % | dependency-blocked |
| 5928.3 | 5964.3 | 39 % | dependency-blocked |
| 6050.3 | 6098.4 | 33 % | memory-blocked |
| 6294.6 | 6330.6 | 37 % | memory-blocked |

## Relink fan-out (L9)

| Library | Components | Mean component unit s | Fan-out cost s |
|---|---|---|---|

## Stage overlap

3 stage(s), 6.5 s of stage time; 0 (0.0 s) started while units still compiled, 3 (6.5 s) after the last unit.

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
