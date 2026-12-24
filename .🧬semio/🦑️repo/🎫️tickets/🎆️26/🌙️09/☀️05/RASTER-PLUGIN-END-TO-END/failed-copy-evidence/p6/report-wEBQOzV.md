# Native build wEBQOzV

## Summary

| Metric | Value |
|---|---|
| Wall | 2560.6 s |
| Compiled units | 1158 |
| Failed units | 1 |
| Unit CPU | 1.17 CPU-h |
| Mean CPU (whole build) | 56.4 % |
| Peak rustc resident (sum) | 2.30 GiB |
| Frozen samples | 39 |
| Peak swap used | 3.45 GiB |

## Phases

| Phase | From s | To s | Mean CPU |
|---|---|---|---|
| head | 0.0 | 62.3 | 25.1 % |
| compile | 62.3 | 2542.2 | 57.2 % |
| tail | 2542.2 | 2560.6 | 46.6 % |

## Passes

| Pass | Profile | Target | Start s | Wall s | Exit | Failed packages |
|---|---|---|---|---|---|---|
| prototype-00-lean | prototype | wasm32-wasip2 | 53.1 | 2490.0 | 101 | semio-hub-raster-component |

## Critical path

| Unit | Unblocked by | Evidence | Ready s | Start s | Wait s | Duration s |
|---|---|---|---|---|---|---|
| semio-ui-contract-window-resource@semio_ui_contract_window_resource (lib, host, prototype+lto-off) | root | root | 254.8 | 254.8 | 0.0 | 0.2 |
| semio-ui-contract@semio_ui_contract (lib, host, prototype+lto-off) | rmeta | owner-inferred | 254.9 | 265.3 | 10.4 | 2.6 |
| semio-framework-manifest-arg-schema@semio_framework_manifest_arg_schema (lib, host, prototype+lto-off) | rmeta | owner-inferred | 267.0 | 312.0 | 45.1 | 8.1 |
| semio-framework-manifest-mutation-inputs@semio_framework_manifest_mutation_inputs (lib, host, prototype+lto-off) | rmeta | owner-inferred | 317.3 | 321.7 | 4.4 | 0.7 |
| semio-framework-manifest-input-compiler@semio_framework_manifest_input_compiler (lib, host, prototype+lto-off) | rmeta | owner-inferred | 322.1 | 322.7 | 0.6 | 0.2 |
| semio-os-kernel-dsl-derive-expand@semio_os_kernel_dsl_derive_expand (lib, host, prototype+lto-off) | rmeta | owner-inferred | 322.8 | 325.2 | 2.4 | 1.5 |
| semio-os-kernel-dsl-derive@dsl_derive (proc-macro, host, prototype+lto-off) | full | owner-inferred | 326.7 | 326.9 | 0.3 | 0.9 |
| semio-os-spr@semio_os_spr (lib, wasm32-wasip2, prototype+lto-off) | full | owner-inferred | 327.9 | 328.3 | 0.4 | 0.5 |
| semio-os-store-one-item@semio_os_store_one_item (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 328.7 | 341.1 | 12.5 | 0.6 |
| semio-os-store-canonical-json@semio_os_store_canonical_json (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 341.4 | 342.0 | 0.6 | 0.4 |
| semio-os-store-ledger@semio_os_store_ledger (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 342.3 | 342.8 | 0.5 | 1.9 |
| semio-os-store-one-item-operation-wire@semio_os_store_one_item_operation_wire (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 343.2 | 344.9 | 1.7 | 0.3 |
| semio-os-store-one-item-publication@semio_os_store_one_item_publication (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 345.1 | 345.6 | 0.5 | 0.9 |
| semio-os-store-snapshot-clone@semio_os_store_snapshot_clone (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 346.1 | 346.9 | 0.7 | 0.4 |
| semio-os-store-replay-operation@semio_os_store_replay_operation (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 347.2 | 347.6 | 0.4 | 0.5 |
| semio-os-store-replay@semio_os_store_replay (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 348.0 | 386.5 | 38.5 | 2.6 |
| semio-os-store-read@semio_os_store_read (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 387.1 | 389.5 | 2.4 | 1.8 |
| semio-os-store-text-io@semio_os_store_text_io (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 390.0 | 393.1 | 3.1 | 1.3 |
| semio-os-store-codec-registry@semio_os_store_codec_registry (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 393.8 | 395.1 | 1.3 | 2.8 |
| semio-os-io@semio_os_io (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 396.1 | 398.3 | 2.2 | 5.3 |
| semio-os-store-initialization-runtime@semio_os_store_initialization_runtime (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 399.2 | 428.4 | 29.2 | 0.5 |
| semio-os-store-engine-core@semio_os_store_engine_core (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 428.7 | 429.3 | 0.6 | 1.0 |
| semio-os-store-engine-live@semio_os_store_engine_live (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 429.9 | 442.6 | 12.6 | 0.5 |
| semio-os-store-engine-bundle@semio_os_store_engine_bundle (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 443.0 | 443.4 | 0.4 | 0.4 |
| semio-os-store-engine-stage@semio_os_store_engine_stage (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 443.7 | 458.1 | 14.4 | 0.9 |
| semio-os-store-engine@semio_os_store_engine (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 458.7 | 459.4 | 0.7 | 0.9 |
| semio-os-store-engine-branch@semio_os_store_engine_branch (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 460.3 | 462.7 | 2.5 | 2.4 |
| semio-os-store-engine-replay@semio_os_store_engine_replay (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 463.1 | 475.5 | 12.4 | 2.0 |
| semio-os-store-engine-command@semio_os_store_engine_command (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 476.8 | 479.9 | 3.1 | 0.4 |
| semio-os-store-space-member@semio_os_store_space_member (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 480.2 | 490.7 | 10.5 | 0.5 |
| semio-os-store-composition@semio_os_store_composition (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 491.1 | 495.7 | 4.6 | 0.6 |
| semio-os-kernel@semio_os_kernel (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 496.1 | 496.7 | 0.7 | 0.3 |
| semio-framework-artifact-space-space@semio_framework_artifact_space_space (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 497.0 | 980.8 | 483.8 | 46.5 |
| semio-os-host-registry@semio_os_host_registry (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 989.1 | 1942.6 | 953.5 | 1.3 |
| semio-os-host-space@semio_os_host_space (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 1943.2 | 2500.2 | 557.0 | 0.8 |
| semio-os@semio_os (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 2500.7 | 2537.5 | 36.8 | 4.8 |
Dependency evidence: 0 exact, 13320 owner-inferred, 0 missing or ambiguous extern edges, 0 missing build-script links. Owner-inferred links match a unique same-pass output directory and crate name with compatible timing; missing evidence can shorten the path.

Critical path length: 2287.4 s.

## Top 20 units by CPU

| Unit | CPU s | Wall s | Peak GiB | Admission wait s |
|---|---|---|---|---|
| semio-s-artifact-stdio-semio-presentation-member@semio_s_artifact_stdio_semio_presentation_member (lib, wasm32-wasip2, prototype+lto-off) | 109.8 | 122.3 | 1.13 | 56.7 |
| semio-s-artifact-stdio-semio-model-member@semio_s_artifact_stdio_semio_model_member (lib, wasm32-wasip2, prototype+lto-off) | 102.1 | 114.1 | 0.95 | 20.3 |
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype+lto-off) | 99.4 | 101.1 | 2.13 | 0.0 |
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype+lto-off) | 88.3 | 89.0 | 1.90 | 33.7 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype+lto-off) | 80.2 | 86.0 | 1.74 | 0.0 |
| semio-s-artifact-stdio-semio-cad-member@semio_s_artifact_stdio_semio_cad_member (lib, wasm32-wasip2, prototype+lto-off) | 73.9 | 84.9 | 1.03 | 0.0 |
| semio-s-artifact-stdio-semio-brep-member@semio_s_artifact_stdio_semio_brep_member (lib, wasm32-wasip2, prototype+lto-off) | 72.6 | 76.9 | 1.38 | 72.1 |
| semio-s-artifact-stdio-semio-animation-member@semio_s_artifact_stdio_semio_animation_member (lib, wasm32-wasip2, prototype+lto-off) | 71.1 | 92.4 | 0.87 | 18.4 |
| semio-s-artifact-stdio-semio-graph-editor@semio_s_artifact_stdio_semio_graph_editor (lib, wasm32-wasip2, prototype+lto-off) | 69.3 | 74.2 | 1.46 | 0.0 |
| semio-s-artifact-stdio-binary-io-registry@semio_s_artifact_stdio_binary_io_registry (lib, wasm32-wasip2, prototype+lto-off) | 63.8 | 71.2 | 0.91 | 40.2 |
| semio-hub-raster-viewer-app@semio_hub_raster_viewer_app (lib, wasm32-wasip2, prototype+lto-off) | 58.1 | 33.9 | 1.81 | 0.0 |
| semio-s-artifact-stdio-semio-mesh-member@semio_s_artifact_stdio_semio_mesh_member (lib, wasm32-wasip2, prototype+lto-off) | 55.2 | 61.8 | 0.83 | 0.0 |
| semio-s-artifact-raster-raster-editor-session@semio_s_artifact_raster_raster_editor_session (lib, wasm32-wasip2, prototype+lto-off) | 50.6 | 52.5 | 1.32 | 0.0 |
| semio-s-artifact-stdio-semio-video-member@semio_s_artifact_stdio_semio_video_member (lib, wasm32-wasip2, prototype+lto-off) | 48.7 | 66.7 | 0.89 | 0.0 |
| semio-s-artifact-stdio-semio-audio-member@semio_s_artifact_stdio_semio_audio_member (lib, wasm32-wasip2, prototype+lto-off) | 46.9 | 54.3 | 0.79 | 0.0 |
| semio-s-artifact-stdio-semio-object-member@semio_s_artifact_stdio_semio_object_member (lib, wasm32-wasip2, prototype+lto-off) | 46.7 | 54.8 | 0.82 | 0.0 |
| semio-s-artifact-stdio-semio-graph-member@semio_s_artifact_stdio_semio_graph_member (lib, wasm32-wasip2, prototype+lto-off) | 46.4 | 53.1 | 0.91 | 0.0 |
| semio-s-artifact-stdio-semio-text-member@semio_s_artifact_stdio_semio_text_member (lib, wasm32-wasip2, prototype+lto-off) | 45.7 | 54.1 | 0.87 | 0.0 |
| semio-framework-artifact-space-space@semio_framework_artifact_space_space (lib, wasm32-wasip2, prototype+lto-off) | 39.9 | 46.5 | 0.99 | 0.0 |
| semio-s-artifact-stdio-semio-flow-member@semio_s_artifact_stdio_semio_flow_member (lib, wasm32-wasip2, prototype+lto-off) | 36.3 | 45.5 | 0.81 | 0.0 |

## Top 20 units by peak

| Unit | Peak GiB | Predicted GiB | Wall s |
|---|---|---|---|
| semio-plugin-actor-input-wire@semio_plugin_actor_input_wire (lib, wasm32-wasip2, prototype+lto-off) | 2.13 | 0.64 | 101.1 |
| semio-plugin-actor-input-decoder@semio_plugin_actor_input_decoder (lib, wasm32-wasip2, prototype+lto-off) | 1.90 | 0.60 | 89.0 |
| semio-hub-raster-viewer-app@semio_hub_raster_viewer_app (lib, wasm32-wasip2, prototype+lto-off) | 1.81 | 0.60 | 33.9 |
| semio-s-artifact-stdio-binary-editor@semio_s_artifact_stdio_binary_editor (lib, wasm32-wasip2, prototype+lto-off) | 1.74 | 0.62 | 86.0 |
| semio-framework-kernel@semio_framework_kernel (lib, wasm32-wasip2, prototype+lto-off) | 1.48 | 0.68 | 20.4 |
| semio-s-artifact-stdio-semio-graph-editor@semio_s_artifact_stdio_semio_graph_editor (lib, wasm32-wasip2, prototype+lto-off) | 1.46 | 0.66 | 74.2 |
| semio-s-artifact-stdio-semio-brep-member@semio_s_artifact_stdio_semio_brep_member (lib, wasm32-wasip2, prototype+lto-off) | 1.38 | 0.60 | 76.9 |
| semio-s-artifact-raster-raster-editor-session@semio_s_artifact_raster_raster_editor_session (lib, wasm32-wasip2, prototype+lto-off) | 1.32 | 0.70 | 52.5 |
| semio-s-artifact-raster-raster-mutations@semio_s_artifact_raster_raster_mutations (lib, wasm32-wasip2, prototype+lto-off) | 1.30 | 0.68 | 25.6 |
| semio-s-artifact-stdio-semio-presentation-member@semio_s_artifact_stdio_semio_presentation_member (lib, wasm32-wasip2, prototype+lto-off) | 1.13 | 0.60 | 122.3 |
| semio-s-artifact-stdio-dwg-snapshot-objects-entities@semio_s_artifact_stdio_dwg_snapshot_objects_entities (lib, wasm32-wasip2, prototype+lto-off) | 1.09 | 0.63 | 29.7 |
| semio-s-artifact-raster-raster-editor-modes@semio_s_artifact_raster_raster_editor_modes (lib, wasm32-wasip2, prototype+lto-off) | 1.08 | 0.64 | 33.9 |
| semio-s-artifact-stdio-dwg-snapshot-objects-styles@semio_s_artifact_stdio_dwg_snapshot_objects_styles (lib, wasm32-wasip2, prototype+lto-off) | 1.05 | 0.62 | 25.1 |
| semio-s-artifact-stdio-semio-cad-member@semio_s_artifact_stdio_semio_cad_member (lib, wasm32-wasip2, prototype+lto-off) | 1.03 | 0.60 | 84.9 |
| semio-s-artifact-stdio-semio-brep-snapshot@semio_s_artifact_stdio_semio_brep_snapshot (lib, wasm32-wasip2, prototype+lto-off) | 1.02 | 0.67 | 33.0 |
| semio-s-artifact-raster-raster-editor-commands@semio_s_artifact_raster_raster_editor_commands (lib, wasm32-wasip2, prototype+lto-off) | 1.01 | 0.69 | 17.8 |
| semio-s-artifact-stdio-dwg-snapshot-document@semio_s_artifact_stdio_dwg_snapshot_document (lib, wasm32-wasip2, prototype+lto-off) | 1.00 | 0.62 | 30.7 |
| semio-framework-artifact-space-space@semio_framework_artifact_space_space (lib, wasm32-wasip2, prototype+lto-off) | 0.99 | 0.65 | 46.5 |
| semio-s-artifact-raster-raster-viewer@semio_s_artifact_raster_raster_viewer (lib, wasm32-wasip2, prototype+lto-off) | 0.97 | 0.62 | 40.7 |
| semio-s-artifact-raster-raster-model@semio_s_artifact_raster_raster_model (lib, wasm32-wasip2, prototype+lto-off) | 0.96 | 0.74 | 38.5 |

## Idle windows

| From s | To s | Mean CPU | Cause |
|---|---|---|---|
| 5.7 | 209.6 | 39 % | dependency-blocked |
| 213.6 | 367.7 | 44 % | dependency-blocked |
| 371.7 | 501.8 | 47 % | dependency-blocked |
| 505.8 | 627.9 | 37 % | dependency-blocked |
| 631.9 | 872.1 | 39 % | dependency-blocked |
| 876.0 | 982.1 | 41 % | dependency-blocked |
| 1052.2 | 1126.4 | 49 % | dependency-blocked |
| 1198.4 | 1230.4 | 53 % | dependency-blocked |
| 1274.5 | 1350.5 | 55 % | dependency-blocked |
| 1376.5 | 1600.6 | 42 % | dependency-blocked |
| 1668.7 | 1778.8 | 40 % | dependency-blocked |
| 1812.8 | 1912.9 | 49 % | dependency-blocked |
| 2396.9 | 2439.0 | 55 % | dependency-blocked |
| 2501.3 | 2559.4 | 50 % | dependency-blocked |

## Relink fan-out (L9)

| Library | Components | Mean component unit s | Fan-out cost s |
|---|---|---|---|

## Stage overlap

2 stage(s), 11.5 s of stage time; 0 (0.0 s) started while units still compiled, 2 (11.5 s) after the last unit.

## Compiler errors

~~~~text
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export: error[E0432]: unresolved import `semio_s_artifact_stdio_dwg_snapshot_objects`
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:   --> .cache/w/c22dc1e8d5/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/./././././🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs:40:5
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:    |
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export: 40 | use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_s_artifact_stdio_dwg_snapshot_objects`
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:    |
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export: help: there is a crate or module with a similar name
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:    |
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export: 40 - use semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObjectBody;
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export: 40 + use semio_s_artifact_stdio_dwg_snapshot::DwgLogicalObjectBody;
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:    |
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export: error[E0432]: unresolved import `semio_s_artifact_stdio_dwg_snapshot_objects_entities`
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:   --> .cache/w/c22dc1e8d5/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/./././././🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs:41:5
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:    |
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export: 41 | use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ use of unresolved module or unlinked crate `semio_s_artifact_stdio_dwg_snapshot_objects_entities`
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:    |
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export: help: there is a crate or module with a similar name
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:    |
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export: 41 - use semio_s_artifact_stdio_dwg_snapshot_objects_entities::DwgEntityBody;
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export: 41 + use semio_s_artifact_stdio_dwg_snapshot::DwgEntityBody;
[prototype-00-lean] semio-s-artifact-stdio-semio-drawing-export@0.1.0 semio_s_artifact_stdio_semio_drawing_export:    |
~~~~

## Cargo errors

| Metric | Value |
|---|---|
| prototype-00-lean | error: could not compile `semio-s-artifact-stdio-semio-kit-member` (lib) |
| prototype-00-lean | Caused by: |
| prototype-00-lean |   process didn't exit successfully: `/Users/ueli/.l/f252/x/p-1d6af6d1/m/u/bin/rustc-wrapper-931b21d198db8877-f03df042 rustc --crate-name semio_s_artifact_stdio_semio_kit_member --edition=2021 '/private/tmp/p6/app/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧰️kit/👥️member/📦️packages/🦀️rust/../../🦀️.rs' --error-format=json --json=diagnostic-rendered-ansi,artifact… |
| prototype-00-lean | error: could not compile `semio-s-artifact-stdio-semio-table-member` (lib) |
| prototype-00-lean | Caused by: |
| prototype-00-lean |   process didn't exit successfully: `/Users/ueli/.l/f252/x/p-1d6af6d1/m/u/bin/rustc-wrapper-931b21d198db8877-f03df042 rustc --crate-name semio_s_artifact_stdio_semio_table_member --edition=2021 '/private/tmp/p6/app/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📊️table/👥️member/📦️packages/🦀️rust/../../🦀️.rs' --error-format=json --json=diagnostic-rendered-ansi,arti… |
| prototype-00-lean | error: could not compile `semio-s-artifact-stdio-semio-document-member` (lib) |
| prototype-00-lean | Caused by: |
| prototype-00-lean |   process didn't exit successfully: `/Users/ueli/.l/f252/x/p-1d6af6d1/m/u/bin/rustc-wrapper-931b21d198db8877-f03df042 rustc --crate-name semio_s_artifact_stdio_semio_document_member --edition=2021 '/private/tmp/p6/app/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/👥️member/📦️packages/🦀️rust/../../🦀️.rs' --error-format=json --json=diagnostic-rendered-ans… |
| prototype-00-lean | error: could not compile `semio-s-artifact-stdio-semio-drawing-export` (lib) due to 2 previous errors |
| prototype-00-lean | [unit-cache] unit semio_hub_raster_viewer_app@semio_hub_raster_viewer_app|wasm32-wasip2|prototype|lib peaked at 1850 MB, above the library budget of 1536 MB (16g worker class); it is not on the carving list: carve it along the domain taxonomy or declare it / Einheit semio_hub_raster_viewer_app@semio_hub_raster_viewer_app|wasm32-wasip2|prototype|lib erreichte 1850 MB und liegt über dem Budget Bibli… |

## Cargo diagnostics

| Metric | Value |
|---|---|
| prototype-00-lean | [unit-cache] semio_framework_mesh_engine: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_framework_mesh_engine: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_plugin_decl_views: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_decl_views: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_plugin_actor_input_decoder: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_actor_input_decoder: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_framework_pixels_jpeg: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_framework_pixels_jpeg: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_plugin_job_child_vcs: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_job_child_vcs: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_plugin_decl_natural_file_media: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_decl_natural_file_media: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_framework_3d_brep_intersect: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_framework_3d_brep_intersect: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_plugin_instance_render: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_instance_render: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_drawing_snapshot: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_drawing_snapshot: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_mesh_snapshot: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_mesh_snapshot: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_image_io: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_image_io: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_binary_io_registry: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_binary_io_registry: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_mesh_examples: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_mesh_examples: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_binary: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_binary: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_png_snapshot: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_png_snapshot: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_png_mutations: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_png_mutations: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_presentation_mut_family: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_presentation_mut_family: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_flow_mut_family: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_flow_mut_family: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_raster_raster_editor_modes: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_raster_raster_editor_modes: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_table: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_table: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_animation_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_animation_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_presentation_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_presentation_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_kit_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_kit_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_table_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_table_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_document_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_document_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | semio-build-scheduler: semio_s_artifact_stdio_semio_kit_member (wasm32-wasip2): compiler broker refused admission: [admission-tempfail] waited 120 s in the compiler queue while Cargo holds its unit locks; Cargo ends to free them and `repo cargo` runs the build again, finished units are kept / 120 s in der Compiler-Warteschlange gewartet, während Cargo seine Einheiten-Sperren hält; Cargo endet, um … |
| prototype-00-lean | [unit-cache] unit refused beyond its memory grant, offered to the fleet or queued again (round 1) / Einheit über ihrer Speicherzuteilung abgelehnt, der Flotte angeboten oder erneut eingereiht (Runde 1) |
| prototype-00-lean | [unit-cache] [admission-tempfail] NOT RUN (capacity, retry later): parent memory wait limit reached for semio_s_artifact_stdio_semio_kit_member, not a compile error, after 137 s; retry with more capacity or an eligible worker / NICHT AUSGEFÜHRT (Kapazität, später erneut versuchen): Speicherwartefrist für semio_s_artifact_stdio_semio_kit_member, kein Kompilierfehler, nach 137 s erreicht; mit mehr K… |
| prototype-00-lean | error: could not compile `semio-s-artifact-stdio-semio-kit-member` (lib) |
| prototype-00-lean | Caused by: |
| prototype-00-lean |   process didn't exit successfully: `/Users/ueli/.l/f252/x/p-1d6af6d1/m/u/bin/rustc-wrapper-931b21d198db8877-f03df042 rustc --crate-name semio_s_artifact_stdio_semio_kit_member --edition=2021 '/private/tmp/p6/app/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧰️kit/👥️member/📦️packages/🦀️rust/../../🦀️.rs' --error-format=json --json=diagnostic-rendered-ansi,artifact… |
| prototype-00-lean | warning: build failed, waiting for other jobs to finish... |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_model_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_model_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | semio-build-scheduler: semio_s_artifact_stdio_semio_table_member (wasm32-wasip2): compiler broker refused admission: [admission-tempfail] waited 120 s in the compiler queue while Cargo holds its unit locks; Cargo ends to free them and `repo cargo` runs the build again, finished units are kept / 120 s in der Compiler-Warteschlange gewartet, während Cargo seine Einheiten-Sperren hält; Cargo endet, u… |
| prototype-00-lean | [unit-cache] unit refused beyond its memory grant, offered to the fleet or queued again (round 1) / Einheit über ihrer Speicherzuteilung abgelehnt, der Flotte angeboten oder erneut eingereiht (Runde 1) |
| prototype-00-lean | [unit-cache] [admission-tempfail] NOT RUN (capacity, retry later): parent memory wait limit reached for semio_s_artifact_stdio_semio_table_member, not a compile error, after 126 s; retry with more capacity or an eligible worker / NICHT AUSGEFÜHRT (Kapazität, später erneut versuchen): Speicherwartefrist für semio_s_artifact_stdio_semio_table_member, kein Kompilierfehler, nach 126 s erreicht; mit me… |
| prototype-00-lean | error: could not compile `semio-s-artifact-stdio-semio-table-member` (lib) |
| prototype-00-lean | Caused by: |
| prototype-00-lean |   process didn't exit successfully: `/Users/ueli/.l/f252/x/p-1d6af6d1/m/u/bin/rustc-wrapper-931b21d198db8877-f03df042 rustc --crate-name semio_s_artifact_stdio_semio_table_member --edition=2021 '/private/tmp/p6/app/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📊️table/👥️member/📦️packages/🦀️rust/../../🦀️.rs' --error-format=json --json=diagnostic-rendered-ansi,arti… |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_value_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_value_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | semio-build-scheduler: semio_s_artifact_stdio_semio_document_member (wasm32-wasip2): compiler broker refused admission: [admission-tempfail] waited 120 s in the compiler queue while Cargo holds its unit locks; Cargo ends to free them and `repo cargo` runs the build again, finished units are kept / 120 s in der Compiler-Warteschlange gewartet, während Cargo seine Einheiten-Sperren hält; Cargo endet… |
| prototype-00-lean | [unit-cache] unit refused beyond its memory grant, offered to the fleet or queued again (round 1) / Einheit über ihrer Speicherzuteilung abgelehnt, der Flotte angeboten oder erneut eingereiht (Runde 1) |
| prototype-00-lean | [unit-cache] [admission-tempfail] NOT RUN (capacity, retry later): parent memory wait limit reached for semio_s_artifact_stdio_semio_document_member, not a compile error, after 131 s; retry with more capacity or an eligible worker / NICHT AUSGEFÜHRT (Kapazität, später erneut versuchen): Speicherwartefrist für semio_s_artifact_stdio_semio_document_member, kein Kompilierfehler, nach 131 s erreicht; … |
| prototype-00-lean | error: could not compile `semio-s-artifact-stdio-semio-document-member` (lib) |
| prototype-00-lean | Caused by: |
| prototype-00-lean |   process didn't exit successfully: `/Users/ueli/.l/f252/x/p-1d6af6d1/m/u/bin/rustc-wrapper-931b21d198db8877-f03df042 rustc --crate-name semio_s_artifact_stdio_semio_document_member --edition=2021 '/private/tmp/p6/app/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/📑️document/👥️member/📦️packages/🦀️rust/../../🦀️.rs' --error-format=json --json=diagnostic-rendered-ans… |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_brep_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_brep_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | error: could not compile `semio-s-artifact-stdio-semio-drawing-export` (lib) due to 2 previous errors |
| prototype-00-lean | [unit-cache] unit semio_hub_raster_viewer_app@semio_hub_raster_viewer_app|wasm32-wasip2|prototype|lib peaked at 1850 MB, above the library budget of 1536 MB (16g worker class); it is not on the carving list: carve it along the domain taxonomy or declare it / Einheit semio_hub_raster_viewer_app@semio_hub_raster_viewer_app|wasm32-wasip2|prototype|lib erreichte 1850 MB und liegt über dem Budget Bibli… |

## Stage cache

| Metric | Value |
|---|---|
| Root | /Users/ueli/.l/f252/x/p-1d6af6d1/m/components/stages |
| Local hits | 0 |
| Fleet hits | 0 |
| Misses | 0 |
| Restored MiB | 0.0 |
| Stored MiB | 0.0 |

## Provenance custody

| Metric | Value |
|---|---|
| Files hashed | 5798 |
| Body bytes read | 8390520840 |
| Distinct file bytes | 4195260420 |
| Reads per file (max) | 2 |
| Final recheck | not reached |
