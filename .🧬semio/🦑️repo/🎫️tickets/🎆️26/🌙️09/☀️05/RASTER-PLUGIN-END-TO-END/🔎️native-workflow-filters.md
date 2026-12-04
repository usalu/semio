# Focused native Raster workflow filters

These are Rust test-name substring filters, paired with the current owning package; each should be run through the existing governed `repo cargo` test route after its compilation succeeds. Confirm nonzero selected test counts. Source review only: no Cargo run or result is claimed.

| Package suffix (`semio-s-artifact-raster-raster-…`) | Filter | Coverage and source owner |
| --- | --- | --- |
| `tests` | `cold_diff_replaces_a_populated_snapshot_without_implicit_map_drop` | Populated replacement and explicit old-owner retirement; `🧬️schema/🔺️diff/🧪️tests/🔬️asset-capacity-vectors/🦀️.rs:37`, mounted by artifact companion. |
| `editor-tests` | `mounted_boot_publishes_the_emblem_pixels_on_the_composite_assets_lane` | Retained demo boot publishes decoded example pixels; `✏️editor/🧪️tests/🔬️unit/🏔️mounted-boot-laws/🦀️.rs:107`. |
| `editor` | `original_reserved_wrapper_imports_real_media_and_returns_completion_on_same_caller` | Original reserved import and same-caller completion; `✏️editor/🎞️reserved-import/🦀️.rs:265`. |
| `editor-tests` | `raster_file_picker_imports_png_as_one_undoable_layer` | Editor file-picker PNG and undoable layer; `✏️editor/🧪️tests/🔬️unit/🧭️layer-and-camera-laws/🦀️.rs:248`. |
| `editor-tests` | `mounted_paint_undo_redo_undo_never_reaches_an_owned_map_drop` | Mounted paint and repeated history lifecycle; `✏️editor/🧪️tests/🔬️unit/🏔️mounted-boot-laws/🦀️.rs:140`. |
| `tests` | `png_command_download_survives_operation_retirement_and_preserves_history` | PNG command download and history preservation; `✏️editor/📤️export/🧪️tests/🦀️.rs:135`, mounted by artifact companion. |

The named unretired-map scenarios remain as explicit current tests: the populated cold-diff replacement and mounted paint/undo/redo/undo filters above; additional `retire_projection_closes_every_owned_map_in_a_displaced_projection` and `retire_cold_closes_every_owned_map_in_a_displaced_diff` cover underlying ownership. Their presence does not establish a current failure or passing result, and does not replace browser archive reimport or download validation. Package mounting is declared by each companion `🦀️.rs`; editor reserved-import is mounted in `✏️editor/🦀️.rs`.
