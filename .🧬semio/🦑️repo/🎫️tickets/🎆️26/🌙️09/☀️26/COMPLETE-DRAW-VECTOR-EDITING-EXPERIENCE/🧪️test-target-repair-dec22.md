# Draw test targets: errors found by reading (Dec 22)

Nothing here is compiled or applied. Apply only after the draw libraries are reported clean.

**Apply in one go:** `python3 -I 🧪️apply-test-target-edits.py` (from this folder). Every match must be exact, or nothing is written; `--check` writes nothing and passed at prepare time (12 files).

`S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets`, `E` = `S/✳️any/✏️editor`.

## Ordered edits

| # | Crate | File | Edit |
| --- | --- | --- | --- |
| 1 | geometry tests | `S/✳️any/🧬️schema/🧮️geometry/📷️raster/🧪️tests/🔬️unit/🦀️.rs` | drop the repeated `fill_tile`/`stroke_tile` tokens |
| 2 | metadata | `S/🏷️metadata/📦️packages/🦀️rust/Cargo.toml` | `testkit` on the mutations dev-dependency |
| 3 | scene-support | `S/✳️any/🧬️schema/🎬️scene/🛟support/📦️packages/🦀️rust/Cargo.toml` | model dev-dependency with `testkit` |
| 4 | editor (library) | `E/🖐️gesture-owners/🦀️.rs` | `carries_over` becomes `pub` |
| 5 | editor tests | `E/🧪️tests/🔬️unit/🎛️selection-laws/🦀️.rs` | page type on 3 `render` calls |
| 6a–e | editor-interaction tests | `E/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs` | remove only the parts that call the removed `paste`; graph, inverse, lock, codec and displacement-at-copy assertions stay |
| 6f | editor tests-2 | `E/📋️clipboard/🧪️tests/🪟️runtime/🦀️.rs` | mount `../📋️paste/🦀️.rs` |
| 7 | editor-commands tests | `E/🎮️commands/✂️delete-selection/🧪️tests/🔬️unit/🦀️.rs` | local `plan` passing English labels |
| 8a | viewer (library) | `S/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🦀️.rs` | split the publication into `raster_surface`, generic over the page source |
| 8b | viewer tests | `…/🖼️canvas/🧪️tests/🔬️unit/🦀️.rs` | the two-lane test against `camera_scene` and `raster_surface` |
| 9a–b | model tests | `S/✳️any/🧬️schema/🧪️tests/🥣️companion/{🦀️.rs,📦️packages/🦀️rust/Cargo.toml}` | mount the two gate tests, add 5 dev-dependencies |

New files already written, unmounted: `E/📋️clipboard/🧪️tests/📋️paste/🦀️.rs`, and under `S/✳️any/🚪️io/🧪️tests/`: `📼️recorded-bytes/🦀️.rs`, `🧱️field-after-paint/🦀️.rs`, `🧫️fixtures/🧾️recorded-bytes/{🔣️.json,🖼️images.json}`.

After applying, run `record_persisted_encodings` once with `--ignored`, on unchanged code, before batch 1.

## Clipboard coverage after the port (`📋️paste`, through the registered verb)

| Removed case | Now |
| --- | --- |
| repeated paste gives new identities, operands rewired | `pasted_dependencies_get_new_identities_every_time` |
| world placement (offset, in place, position) | `pasted_world_placement_matches_the_neutral_fixture` |
| operand displacement under a new parent | `pasted_boolean_operands_keep_their_displacement_under_a_new_parent` |
| asset arrives, inverse removes it | `pasted_images_bring_their_asset_and_undo_takes_it_back` |
| paste order (new: `front`, `behind`) | `paste_order_puts_the_copy_in_front_of_or_behind_the_selection`; the stack-slot fixture test stays |

One assertion changes form: the old test counted 2 planned operations for an image paste; the verb test checks the result and its undo instead.

## Viewer: what the test proves

The canvas surface names both lanes it serves outside the document, `layers` and `rasterSources`, with their byte lengths, and frames the mounted bounds. **The property exists**: `render_mounted` passes the raster lane to `canvas2d_surface_from_borrowed_pages` (`👁️viewer/…/🖼️canvas/🦀️.rs:192-198`), and the framework adds the layers lane from the inline records (`🔌️plugin/🪟️window/🦀️.rs:686-693`). No product gap. The old test used two names that exist nowhere. `LaneView` needs a type private to the mounted crate, hence the small split in 8a.

## Recorded bytes: what the set covers (checked by reading the fixtures)

- Image with crop: all-fields `photo` (`tile`, crop), and again in `🖼️images.json`.
- Image without crop: `🖼️images.json` `photo-whole`; the SQLite fixture's image (`crop: null`).
- Image reference: an image layer names its pixels by `imageKey` into the document `assets`. Draw stores no `ImageReference` (today's replication type): no draw file names it, and no draw mutation overrides `references()`. That is a product question for the image-reference author, not a gap in this set.

## Field after `paint` (settled by reading)

Written and read back. The printer orders keyed fields scalar, composite, table, statements whatever the declaration order (`🗣️dsl/🧬️schema/🖨️printing/🦀️.rs:265-272, 352-353`); the parser reads keys, tables and blocks first and the statements field last (`📒️records-and-tables/🦀️.rs:79-80, 112-115`). Only one `statements` field per record is read (`:79`).

## What reading cannot settle

- Older framework signatures (app fixture, history, job, retirement, allocation, store, replay, SQLite, IO control), trait bounds, borrows and macro expansion, mostly in the funded-job tests.
- The new paste, viewer, recorded-bytes and field-after-paint tests are uncompiled.
- `i_overlay` calls in the region-operations test.
- At run time: two scene tests drop a job or retirement without closing it and may panic.
