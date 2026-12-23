# 💠️ lowpoly: import/export cells

State on 2026-12-23: code complete and `mesh-matrix.py` reports `💠️lowpoly: complete`. **Nothing of the Rust has been compiled or run yet** (waiting for the central lock refresh; the fleet refused both submissions: shared store unreachable / observation timeout).

Paths are relative to `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`. Tests named below are in `🚪️io/🧪️tests/🔬️unit/🦀️.rs` unless stated.

| cell | state | test (written, not run) | oracle |
|---|---|---|---|
| gltf/glb import | done | `gltf_import_preserves_…`, `gltf_import_admits_…`, `every_model_format_carries_the_surface_back` | gltf |
| gltf/glb export | done | `the_gltf_crate_reads_the_exported_scene_with_its_texture` | gltf |
| obj import | done | `third_party_readers_agree_on_the_imported_triangle` | tobj |
| obj export | done | `tobj_reads_the_exported_obj_with_its_material` | tobj |
| stl import | done | `third_party_readers_agree_on_the_imported_triangle` | stl_io |
| stl export | done | `stl_io_reads_both_stl_exports` | stl_io |
| ply import | done | `third_party_readers_agree_on_the_imported_triangle` (vertex count only on the oracle side) | ply-rs |
| ply export | done | `ply_rs_reads_both_ply_exports` | ply-rs |
| dxf import | done (new) | `the_dxf_crate_reads_our_export_and_writes_an_import_with_a_counted_line` | dxf |
| dxf export | done (new) | same | dxf |
| dwg import | done | `every_model_format_carries_the_surface_back` | gap: no independent DWG library available |
| dwg export | done, now honours up axis and triangulate | same | gap: same |
| las export | done | `the_las_and_png_crates_read_the_point_and_picture_exports` | las |
| las import | n/a: a LAS point cloud has no faces; a lowpoly document holds polygon surfaces, so the points would be invisible and uneditable | | |
| json import | done (new in editor) | `json_and_txt_files_add_whole_objects_…`, `serde_json_reads_and_edits_the_exported_document` | serde_json |
| json export | done (new in editor) | same | serde_json |
| txt import/export | done (new in editor) | `json_and_txt_files_add_whole_objects_…` | n/a: own text grammar |
| png export | done | `the_las_and_png_crates_…` | png |
| png import | n/a: a picture carries no geometry (no longer advertised) | | |

## What changed
- One pair `LOWPOLY_IMPORT_STDIO_KINDS` / `LOWPOLY_EXPORT_STDIO_KINDS` in `🧬️schema/📸️snapshot`, read by io and `ArtifactKindSpec`; test `the_offered_formats_are_exactly_the_advertised_kinds` ties the editor's table and extensions to it.
- `🚪️io/🔀️exchange`: one row per export format (`EXPORT_ROWS`); `import_objects` for picker and drop.
- Losses: every export names what the document holds and the format cannot (`formats.json`, test `every_export_names_…`); imports name skipped DXF/DWG entities, glTF animations/skins/cameras, OBJ lines/points, dropped faces, merged parts. Shown as one `Effect::Notify` with en and de labels (`🎮️commands/📤️media` test `losses_become_one_localized_notice`).
- Picker: `dxf`, `json`, `txt` added with en+de labels; fault text for unsupported types updated.
- `🧪️tests/🔀️io-lowpoly-1` gained the `dxf` row. `🔀️io-mesh` fixture: `import las` and `import png` moved to `na` in the lowpoly row.

## Manifests (locks not touched)
Workspace `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly` (and `🏭️bridge`): io gained `semio-framework-async`, `stdio-dxf`, `stdio-semio-mesh-import`; dev `dxf 0.6`, `las 0.11`, `png 0.18.1`.

## Not run
All Rust tests and `cargo check`.

## Run
`repo test-file -- "✏️s/🔌️plugins/🧪️tests/🔀️io-mesh/🟦️.ts"` (run 20261223T211617116Z-56724-hdp5ll, snapshot 9e4d12c6df12): 45 pass, 18 fail; no failure names lowpoly. The failures are other artifacts' rows.

## To run after the lock refresh
`fleet-when-fresh.sh --on any --seconds=900 --language=en cargo check ✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly`, then `-p semio-s-artifact-lowpoly-lowpoly-io --lib` and `-p semio-s-artifact-lowpoly-lowpoly-commands` tests.
