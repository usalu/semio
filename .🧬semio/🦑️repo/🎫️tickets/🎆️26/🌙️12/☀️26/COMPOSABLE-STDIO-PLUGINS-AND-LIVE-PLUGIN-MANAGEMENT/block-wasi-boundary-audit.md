# Block WASI source boundary audit

The active Block component's static normal dependency closure was recorded by run 20261229T181441513Z-74811-kcxkdv. The current source closures were measured with the same Rust source reader and effective identity policy, and compared independently with SQLite by `block-boundary-audit.test.ts` (run 20261229T181530737Z-87455-0y4m2s). All three resolve to 262,144 bytes, 32 files and 4,000 active lines; none is currently admitted:

| Package | Bytes | Files | Active lines |
| --- | ---: | ---: | ---: |
| semio-s-artifact-block-2d-editor | 201,329 | 35 | 3,113 |
| semio-s-artifact-block-3d-editor-commands | 143,609 | 46 | 2,301 |
| semio-s-artifact-block-5d-editor | 305,357 | 44 | 4,754 |

A concrete 3D candidate is a config-command package owning the nine independent `set_active_representation`, `set_brush_flip`, `set_brush_radius`, `set_brush_vortex_kind`, `set_camera`, `set_window_arrangement`, `set_window_representations`, `set_window_spacing`, and `toggle_window_representation` modules. Each imports model, mutation and editor-config owners directly and has no `crate::` reference; the 3D editor imports these through `semio_s_artifact_block_3d_editor_commands` and dispatches their payloads. The Block 3D editor manifest is the only consumer manifest of that commands package in the Block tree (the artifact workspace also declares it). Rewire that editor and its command dispatch to the new owner, with lock and behavioral tests. Nine files alone leave the original at approximately 37 files, so a second coherent family is necessary.

A possible subsequent media family includes export source/catalog/snapshot and mesh/open imports, but snapshot import calls `set_active_example::load_document_effect` and snapshot export calls `export_brep_source`; those edges must remain internal or be replaced by an explicit interface. This is a candidate, not an already validated split. No product files were edited or release compilation performed.

## Implemented command and editor boundaries

Block 3D commands now delegate configuration, surface, and placement commands to `semio-s-artifact-block-3d-editor-interaction-commands` and document loading/editing to `semio-s-artifact-block-3d-editor-document-commands`; the aggregate explicitly reexports those modules. The language-neutral fixture `block-3d-command-boundary.json`, compared by Bun and SQLite in run 20261229T182703992Z-70110-qtz2if, admits the aggregate at 126,112 bytes / 32 files / 1,970 lines, and both extracted packages.

Block 2D editor support (config, presence, terminology) now belongs to `semio-s-artifact-block-2d-editor-support`; run 20261229T182806573Z-76238-ib4ill admits its fixture and original editor at 173,330 bytes / 30 files / 2,690 lines. Shared locks, Rust compilation and behavior tests remain coordinated by the parent. Block 5D remains oversized; its analogous support leaves alone do not reach the 32-file limit, and the command modules reference editor-owned state and require further ownership design.

## 5D editor extraction

The support owner now contains config, presence, terminology and entity primitives, and entity commands depend on that owner's typed interface. The independent language-neutral fixture and SQLite comparison (run 20261229T183040952Z-94917-7lo139) admit all three owners: editor 222,157 bytes / 24 files / 3,280 active lines; support 69,956 / 7 / 1,193; commands 15,314 / 15 / 327. Managed lock and Rust behavioral checks remain pending.
