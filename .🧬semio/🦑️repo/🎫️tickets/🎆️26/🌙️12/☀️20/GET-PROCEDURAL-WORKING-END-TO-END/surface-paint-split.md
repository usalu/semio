# ✂️ Split of `semio-framework-surface-paint`

Applied to `release27`, the sealed capture `c/f58975f9e9af` and `import27` (paint sources identical in all three). The live repo had not split this crate and was not edited.

## New crate

`semio-framework-surface-paint-layers` in `🧰️framework/🔨️modules/🗺️surface/🎨️paint/🗂️layers/`: the host-free part of surface paint.

- Moved there: `⚠️errors-and-pixels`, `📄️document-json`, `🧩️compositing`, and from `✍️gesture`: `🖌️live-stroke`, `📌️held-previews` (with `🩹️patch`), `🪢️compaction`, `📮️resend`.
- New module files cut from the facade: `📥️upload-queue` (from `📥️image-upload`), `✏️paint-edit` (`PaintTarget`, `EditParams`, `PaintEditCommand` from `✍️gesture`).
- `gradient_color` moved to the patch module, `RETOUCH_PATH_BYTES` to compaction, `layer_pixel_buffer_key` to the new root. The test-only brightness and blur helpers moved into the facade unit tests.
- Public paths of the facade are unchanged through re-exports. One visibility change: `PaintEditCommand::target` is now a public field, because the facade's gesture constructs the record.

## Measured (admission counter, limit 4000)

| crate | lines | bytes | files |
| --- | --- | --- | --- |
| `semio-framework-surface-paint` (was 4899) | 3733 | 191982 | 15 |
| `semio-framework-surface-paint-layers` | 1208 | 64423 | 11 |

Closures of `surface`, `node-graph` and `editor` (216 path crates, `second-build/engine-limits.py`): 0 over. Above 90 %: `semio-framework-replication-history` 260353/262144 bytes (99 %), `semio-framework-replication-retained` 248909/262144 bytes (95 %), `semio-framework-surface-paint` 3733/4000 lines (93 %).

## Other files per tree

- `🧰️framework/Cargo.toml` (member), facade `Cargo.toml` (path dependency), `📋️build-owners.json`.
- `🌱️value/🎟️control/🧬️contract/📦️effect/🧪️tests/source-hazards.test.ts` (moved compositing path).
- `Cargo.lock` (edited by script, not by cargo): `.`, `🧰️framework` (with the `image` dev-dependency, member there), `✏️s`, `✏️s/🧑‍💻dev/🧹️fixture-sweep`, `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services`, `✏️s/🧑‍💻dev/💡️services`, `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap`, `…/🏔️gisterrain`, `✏️s/🔌️plugins/🌍️gis/🏭️bridge`, `🌎️hub`.
- The brep flow extension lock does not name the facade.

Reapply to another tree: `python3 -I second-build/surface-paint-split.py <tree>`.

## Not verified

- Rust tests (facade unit tests, moved live-stroke and compaction tests) and TypeScript tests were not run.
- Locks other than the ones the engine builds resolve were not checked by cargo (`cargo metadata` is refused outside the launcher).
- Native and `wasm32-wasip2` builds of the two crates were not compiled.
- The moved code carries its earlier `unused_qualifications` warnings.

## Engine results (`T/engines.sh`, sealed capture)

- First `surface` run: exit 0 (07:15). It showed four unused imports from the split, fixed in all three trees afterwards.
- `node-graph`: exit 1 (07:35). The source limit passes; the compile fails on `error[E0560]: struct TerrainTileCounts has no field named stroke_limited` (`♾️infinite/🌍️world/🧱️scene/🦀️.rs:340`). The capture, `release27` and `import27` have an older `🗺️surface/🏔️terrain/🚦️load-status/🦀️.rs` than the code using it; the live repo's copy has the field (and newer messages). Not changed: it is outside this split.
- Second `surface` run on the final source: exit 0 (07:40), no unused-import warnings in the paint crates.
