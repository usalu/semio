# 🧾️ DWG canvas performance report (2026-12-24)

All edits are in `/private/tmp/dwg-next`. **Nothing was compiled or run** (by instruction). Changed Rust files were parsed with `rustfmt`; signatures were read by hand.
`AC = 🏅️standards/🔟ac1024/🪆️subsets/✳️any`.

## Host findings
| Question | Finding |
|---|---|
| Does pan and zoom reach the plugin? | Editor: yes, `setCamera`, debounced after the host has already moved. Viewer: no, the camera stays in the host. |
| Payload limits | 128 nodes per surface body, ~16.8 KB per text leaf (so ~2 MB inline at most), 4 MB per window resource, content batches of 768 KB or 96 resources, chunks of 8–32 KB. |
| Chunking and addressing | `CanvasManifest`: the layers lane lists `{id, content: <digest>.<bytes>}`; the host asks for unknown chunks, keeps the old records of a chunk while its successor loads and shows a progress bar. |

By that arithmetic the old inline canvas could not be published above ~2 MB (about 10 000 lines). A browser must confirm this.

## What changed
- **Cached picture** (`AC/👁️viewer/🖼️canvas/🗺️picture`): one per window and space (4 kept), keyed by scene build (document revision), theme, lineweights, zoom bucket and hidden layers.
- **Groups**: head, selection, background, then runs of entities with boundaries chosen by handle hash (64 entities on average). An edit repaints and re-sends only the touched run. `DwgScene::update` now returns the touched handles.
- **Publication**: pictures above 256 KB go out through `canvas_manifest_surface`; smaller ones stay inline.
- **Level of detail**: `DwgSceneItem::drawable`, the predicate of `DwgScene::visible`, per zoom bucket. The viewer keeps every object, because its zoom never reaches the plugin (before, it dropped objects under 1 unit and small texts for good).
- **Scene cache**: reused across header changes that do not affect projection (the handle seed forced a full rebuild on every created object).
- **Topology**: `dwg-object` and `dwg-space` (and the viewer's three domains) are `Flat`, so picks and edits never list the drawing. The framework no longer prunes deleted ids; commands, copy and cut filter them.
- **Export**: PNG and PDF run as retained work in slices of 2 000 items with progress and cancel, one final encoding step.
- **Origin**: re-anchored after an update only when the drawing is farther than max(extent, 4096) from it; then everything is repainted and the view is framed again.
- **Draw order** (coordinator finding 2): the code already sorts by `mapped sort handle, else own handle`, the same as `🧭️edits/🔧️modify`. Unchanged.

## Payload sizes for 100 000 lines (computed, not measured)
A line record is 205 B.

| Event | Sent |
|---|---|
| First picture | ~20.5 MB in ~900–1 300 chunks, manifest ~70–105 KB, ~27 content batches |
| Hover | ~0.3 KB overlay, no chunk |
| Select one | ~1.5 KB overlay, ~0.1 KB selection chunk, one manifest entry (its lane leaf ~4 KB) |
| Move one | one chunk of 13–32 KB, one manifest leaf ~4 KB, ~1.5 KB overlay |
| Pan, zoom inside a bucket | spine < 0.3 KB; after a zoom also the overlay and the head record (< 2 KB) |
| Zoom across a bucket | only chunks whose records differ (culling, dashes, small text) |

The law `a_repaint_of_100_000_objects_sends_only_what_changed` (editor canvas window tests) bounds hover, selection, camera, move and zoomed-out sizes.

## Not done or limited
- **Framework bug, not fixed (outside this folder):** `📐️Canvas2dHost/🔤️text-edit/🟦️.tsx` calls `JSON.parse(layersJson)`, which is not JSON for a manifest picture. In drawings above 256 KB the on-canvas entry field will not appear. Fix: use `canvas2dLayerRecords`. `🎯️keyboard-cursor` and `🖱️cursors` have the same pattern (DWG uses neither).
- Opening has no progress or cancel: `decode_natural_file` is synchronous. The first paint and each scene build are one step.
- DXF and SVG export are one step. The progress text has no numbers.
- No viewport culling (a pan would have to re-send). The browser still folds the overlay over all records and paints them every frame.
- Still O(n) per edit inside the plugin: object comparison, snapshot clone, grouping pass, panel index; without a pinned revision also a drawing comparison per repaint.

## A compiler or browser must confirm
- Build and tests of `-p semio-s-artifact-stdio-dwg-editor`, `-p …-dwg-editor-ac1018`, `-p …-dwg-scene`. No new dependencies.
- `node.accessibility.description` assignment and the closure signatures of the two `present` functions.
- Run time of the 100 000 law in a debug build (`from_drawing` and the scene build were not timed).
- In the browser: chunks arrive and fill in, hover and pan stay smooth at 100 000 objects, export shows progress and cancels, framing after the first paint.

## Changed files (under AC)
`👁️viewer/{🦀️.rs,🖼️canvas/🦀️.rs,🖼️canvas/🗺️picture/{🦀️.rs,🧪️tests/🦀️.rs} (new),🎭️modes/👁️view/🪟️windows/🪟️main/🦀️.rs}`,
`✏️editor/{🦀️.rs,🎮️commands,🕹️interaction,📋️clipboard}/🦀️.rs`, `✏️editor/📤️export/{🦀️.rs,🧪️tests}`, `✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/{🦀️.rs,🧪️tests}`,
`🎬️scene/{🦀️.rs,🎯️query,🧪️tests}`, `🎬️scene/🏗️project/🦀️.rs` (only `PartialEq` on `Settings`; that file belongs to the other session),
and `4️⃣ac1018/🪆️subsets/✳️any/👁️viewer/🦀️.rs`.
