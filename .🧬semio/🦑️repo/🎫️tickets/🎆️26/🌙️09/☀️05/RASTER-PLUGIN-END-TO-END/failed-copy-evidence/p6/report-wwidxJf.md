# Native build wwidxJf

## Summary

| Metric | Value |
|---|---|
| Wall | 171.4 s |
| Compiled units | 7 |
| Failed units | 1 |
| Unit CPU | 0.10 CPU-h |
| Mean CPU (whole build) | 58.3 % |
| Peak rustc resident (sum) | 2.67 GiB |
| Frozen samples | 19 |
| Peak swap used | 1.85 GiB |

## Phases

| Phase | From s | To s | Mean CPU |
|---|---|---|---|
| head | 0.0 | 46.2 | 38.1 % |
| compile | 46.2 | 152.2 | 68.1 % |
| tail | 152.2 | 171.4 | 48.3 % |

## Passes

| Pass | Profile | Target | Start s | Wall s | Exit | Failed packages |
|---|---|---|---|---|---|---|
| prototype-00-lean | prototype | wasm32-wasip2 | 40.7 | 112.1 | 101 | semio-hub-raster-component |

## Critical path

| Unit | Unblocked by | Evidence | Ready s | Start s | Wait s | Duration s |
|---|---|---|---|---|---|---|
| semio-s-artifact-stdio-semio-kit-member@semio_s_artifact_stdio_semio_kit_member (lib, wasm32-wasip2, prototype+lto-off) | unknown | missing | 87.2 | 87.2 | 0.0 | 17.0 |
| semio-s-artifact-stdio-semio@semio_s_artifact_stdio_semio (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 89.0 | 89.4 | 0.4 | 13.5 |
| semio-s-artifact-raster-raster-editor@semio_s_artifact_raster_raster_editor (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 92.9 | 104.8 | 11.9 | 7.8 |
| semio-hub-raster-editor-app@semio_hub_raster_editor_app (lib, wasm32-wasip2, prototype+lto-off) | rmeta | owner-inferred | 107.7 | 115.0 | 7.3 | 37.3 |
Dependency evidence: 0 exact, 7 owner-inferred, 159 missing or ambiguous extern edges, 15 missing build-script links. Owner-inferred links match a unique same-pass output directory and crate name with compatible timing; missing evidence can shorten the path.

Critical path length: 65.1 s.

## Top 20 units by CPU

| Unit | CPU s | Wall s | Peak GiB | Admission wait s |
|---|---|---|---|---|
| semio-hub-raster-editor-app@semio_hub_raster_editor_app (lib, wasm32-wasip2, prototype+lto-off) | 154.7 | 37.3 | 2.74 | 0.9 |
| semio-s-artifact-stdio-semio-document-member@semio_s_artifact_stdio_semio_document_member (lib, wasm32-wasip2, prototype+lto-off) | 61.1 | 18.9 | 1.32 | 21.9 |
| semio-s-artifact-stdio-semio-kit-member@semio_s_artifact_stdio_semio_kit_member (lib, wasm32-wasip2, prototype+lto-off) | 55.4 | 17.0 | 1.13 | 40.7 |
| semio-s-artifact-stdio-semio-table-member@semio_s_artifact_stdio_semio_table_member (lib, wasm32-wasip2, prototype+lto-off) | 52.2 | 22.0 | 1.11 | 0.0 |
| semio-s-artifact-raster-raster-editor@semio_s_artifact_raster_raster_editor (lib, wasm32-wasip2, prototype+lto-off) | 15.4 | 7.8 | 1.02 | 0.0 |
| semio-s-artifact-stdio-semio@semio_s_artifact_stdio_semio (lib, wasm32-wasip2, prototype+lto-off) | 12.9 | 13.5 | 0.89 | 0.0 |
| semio-s-artifact-raster-raster@semio_s_artifact_raster_raster (lib, wasm32-wasip2, prototype+lto-off) | 0.9 | 0.9 | 0.61 | 0.0 |

## Top 20 units by peak

| Unit | Peak GiB | Predicted GiB | Wall s |
|---|---|---|---|
| semio-hub-raster-editor-app@semio_hub_raster_editor_app (lib, wasm32-wasip2, prototype+lto-off) | 2.74 | 0.60 | 37.3 |
| semio-s-artifact-stdio-semio-document-member@semio_s_artifact_stdio_semio_document_member (lib, wasm32-wasip2, prototype+lto-off) | 1.32 | 0.60 | 18.9 |
| semio-s-artifact-stdio-semio-kit-member@semio_s_artifact_stdio_semio_kit_member (lib, wasm32-wasip2, prototype+lto-off) | 1.13 | 0.60 | 17.0 |
| semio-s-artifact-stdio-semio-table-member@semio_s_artifact_stdio_semio_table_member (lib, wasm32-wasip2, prototype+lto-off) | 1.11 | 0.60 | 22.0 |
| semio-s-artifact-raster-raster-editor@semio_s_artifact_raster_raster_editor (lib, wasm32-wasip2, prototype+lto-off) | 1.02 | 0.71 | 7.8 |
| semio-s-artifact-stdio-semio@semio_s_artifact_stdio_semio (lib, wasm32-wasip2, prototype+lto-off) | 0.89 | 0.63 | 13.5 |
| semio-s-artifact-raster-raster@semio_s_artifact_raster_raster (lib, wasm32-wasip2, prototype+lto-off) | 0.61 | 0.61 | 0.9 |

## Idle windows

| From s | To s | Mean CPU | Cause |
|---|---|---|---|
| 5.2 | 71.6 | 46 % | dependency-blocked |

## Relink fan-out (L9)

| Library | Components | Mean component unit s | Fan-out cost s |
|---|---|---|---|

## Stage overlap

2 stage(s), 12.6 s of stage time; 0 (0.0 s) started while units still compiled, 2 (12.6 s) after the last unit.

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
| prototype-00-lean | error: could not compile `semio-s-artifact-stdio-semio-drawing-export` (lib) due to 2 previous errors |

## Cargo diagnostics

| Metric | Value |
|---|---|
| prototype-00-lean | [unit-cache] semio_framework_mesh_engine: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_framework_mesh_engine: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_plugin_decl_views: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_decl_views: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_plugin_decl_natural_file_media: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_decl_natural_file_media: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_plugin_job_child_vcs: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_job_child_vcs: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_plugin_actor_input_decoder: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_actor_input_decoder: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_plugin_instance_render: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_plugin_instance_render: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_framework_pixels_jpeg: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_framework_pixels_jpeg: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_framework_3d_brep_intersect: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_framework_3d_brep_intersect: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_drawing_snapshot: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_drawing_snapshot: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_mesh_snapshot: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_mesh_snapshot: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_mesh_examples: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_mesh_examples: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_binary_io_registry: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_binary_io_registry: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_binary: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_binary: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_image_io: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_image_io: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_png_snapshot: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_png_snapshot: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_png_mutations: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_png_mutations: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_presentation_mut_family: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_presentation_mut_family: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_flow_mut_family: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_flow_mut_family: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_raster_raster_editor_modes: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_raster_raster_editor_modes: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_table: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_table: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_presentation_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_presentation_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_animation_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_animation_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_model_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_model_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_value_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_value_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] semio_s_artifact_stdio_semio_brep_member: the memory broker did not admit the unit within 60 s; waiting for broker admission without holding a compile slot / [unit-cache] semio_s_artifact_stdio_semio_brep_member: der Speicher-Broker hat die Einheit innerhalb von 60 s nicht zugelassen; die Einheit wartet ohne Compile-Slot auf die Zulassung durch den Broker |
| prototype-00-lean | [unit-cache] unit semio_hub_raster_viewer_app@semio_hub_raster_viewer_app|wasm32-wasip2|prototype|lib peaked at 1850 MB, above the library budget of 1536 MB (16g worker class); it is not on the carving list: carve it along the domain taxonomy or declare it / Einheit semio_hub_raster_viewer_app@semio_hub_raster_viewer_app|wasm32-wasip2|prototype|lib erreichte 1850 MB und liegt über dem Budget Bibli… |
| prototype-00-lean | error: could not compile `semio-s-artifact-stdio-semio-drawing-export` (lib) due to 2 previous errors |
| prototype-00-lean | warning: build failed, waiting for other jobs to finish... |
| prototype-00-lean | [unit-cache] unit semio_hub_raster_editor_app@semio_hub_raster_editor_app|wasm32-wasip2|prototype|lib peaked at 2810 MB, above the library budget of 1536 MB (16g worker class); it is not on the carving list: carve it along the domain taxonomy or declare it / Einheit semio_hub_raster_editor_app@semio_hub_raster_editor_app|wasm32-wasip2|prototype|lib erreichte 2810 MB und liegt über dem Budget Bibli… |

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
| Files hashed | 5826 |
| Body bytes read | 8854561510 |
| Distinct file bytes | 4427280755 |
| Reads per file (max) | 2 |
| Final recheck | not reached |
