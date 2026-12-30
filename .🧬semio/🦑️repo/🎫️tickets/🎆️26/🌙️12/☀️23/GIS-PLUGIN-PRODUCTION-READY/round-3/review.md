# 🔍️ Round 3 integration review (A, B, C, F)

## Compile state (metadata type-check, not a cargo build, nothing linked or run)
- Method: `rustc --emit=metadata` over the live sources, externs taken from the lane's `target-next` libraries, GIS crates rebuilt in dependency order into a scratch folder.
- Passes: every gismap library crate (features, editor, viewer window, artifact), every gisterrain library crate (inferences, editor, artifact), the hub GIS component and the four registrations.
- The terrain editor failed until `✏️editor/📌️panels/🦀️.rs` mounted the alpine-valley and volcano-crater examples. Somebody else made that edit during this review (15:09); it was not made here.
- Not checkable this way: test targets that need `artifact-app-testing` or crates.io dev-dependencies (editor unit, context-menu, terrain mounted tests).

## Fixed
- Geometry results minted ids unique only within their own collection, although a selection names features by id across all collections. `duplicate_features` and `geometry_operations::created` now share `taken_ids` / `fresh_id` (`🎮️commands/🗺️features/🦀️.rs`).
- Union, intersection and difference took attributes and style from the first selected source even when that was a skipped position or route. They now take them from the first selected region (`🧮️geometry-operations/🦀️.rs`, `GeometryJob::styled`).
- `Cargo.lock` of hub, gismap and gisterrain lacked the new edges (gismap → deflate, gis2d → base64, terrain inferences → deflate, pixels). Added by hand; only edges to packages already locked.
- New test `geometry_results_take_ids_no_collection_holds` (`🗺️features/🧪️tests/🔬️unit/🦀️.rs`, fixture `🧫️fixtures/🆔️fresh-ids/🔣️.json`). Type-checked alone; **not run**, and no red run beforehand. No third-party reproduction (id choice and attribute source only).

## Checked by reading, no change
- The new gismap commands: manifest, job classification, command enum, retained tool ids, publication contracts, `command_from_action`, `handle`, retained work, context menu, bilingual refusals, one publication each.
- Terrain ramp and noise: argument list, utilities with keys `p`, `n`, parsing of `seed`.
- Parsers, exporters and elevation readers were not reviewed line by line.

## Remaining
- `✏️editor/📌️panels/📦️packages/🦀️rust/🦀️.rs` (terrain) is dead: the crate's `[lib]` is `../../🦀️.rs`. It duplicates the panel mounts and should be deleted by its owner.
- From the worker reports, unchanged: replay clones the snapshot per operation (framework), one geometry boolean per turn can exceed 10 ms, some terrain outcome messages are English only.
