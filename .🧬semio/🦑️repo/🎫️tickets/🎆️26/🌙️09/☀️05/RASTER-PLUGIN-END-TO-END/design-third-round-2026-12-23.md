# Third round: quick mask, symmetry painting, pattern fill, view rotation (2026-12-23)

Pure parts only. **Nothing is mounted**: no command, no UI, no existing crate, manifest, lock file, registry or `package.json` changed.

`P` = `🧰️framework/🔨️modules/🔲️pixels`, `C` = `🧰️framework/🔨️modules/🖼️canvas/📷️camera/🔄️rotation`.

## What was written

Each folder holds `🧬️schema/🔣️.json`, `🦀️.rs`, `🟦️.ts`, `🧪️tests/{🦀️.rs,🟦️.ts,🧫️fixtures/🔣️.json}`, `📦️packages/🦀️rust/Cargo.toml`.

| Folder | Holds |
| --- | --- |
| `P/🧭️tile-cover` | the tiles a set of rectangles touches (row major, once each); the work list and progress total of the three operations |
| `P/🎭️quick-mask` | painting on a coverage plane, plane ↔ selection spans, red overlay |
| `P/🪞️symmetry` | mirror and radial copies, one combined coverage, brush and eraser |
| `P/🧶️pattern` | repeating pattern with whole-number scale, offset, opacity, pixels or mask |
| `C` | screen ↔ document with rotation, zoom, pan; bounds; hit tests; anchored zoom and turn; fit |

All five are domain neutral, so none sits under the raster plugin. A folder inside `🧬️mutations` would be picked up by the mutation laws, so the raster leaves are written at mounting.

The fixture generators are `third-round-fixtures-{quick-mask,symmetry,pattern}.ts` beside this note.

### Standalone crates

The five `Cargo.toml` files are **not** root workspace members: a new member without its `Cargo.lock` entry would fail every `--locked` or `--offline` build. Each declares an empty `[workspace]`, spells out `rust-version` and `serde_json`, and nothing depends on it. **No Rust was compiled**; `rustfmt --emit stdout` accepts every file. Mounting: add to `members`, replace `[workspace]` with `workspace = "…"`, take `rust-version`, `serde_json` and `[lints]` from the workspace, run `repo cargo … update --workspace --offline`.

## Operations and verbs

Verbs come from `APPROVED_VERBS` (`🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/🦀️.rs`); the TypeScript tests check them against its schema. EN and DE texts are in the schemas (`x-semio-label`, `x-semio-ui`); Rust labels and refusal notices are written with the leaves.

| Operation | Verb / kind / record | Where it lives |
| --- | --- | --- |
| quick mask stroke | `paint` / `paint-selection` / `PaintedSelection` | local ephemeral selection (`RasterPixelSelection`, config). No document history |
| symmetric stroke | `paint` / `paint-stroke` / `PaintedStroke` | a new `symmetry` field on the existing leaf, not a second leaf. The intent is stored, never the copies, so editing the count or the centre replays |
| pattern fill | `paint` / `fill-pattern` / `PaintedPattern` | new document leaf beside `fill-selection` |
| view rotation | none | local ephemeral view state |

## Tile form

| Operation | Tiles touched | Neighbourhood | Second input | Order |
| --- | --- | --- | --- | --- |
| quick mask | those a stroke segment's box reaches | 0 | none; a tiled selection mask holds coverage in alpha, as `Selection::Mask` does | any |
| symmetry | those a segment box of any copy reaches | 0, against the tile as it was before the stroke | none | any |
| pattern fill | those of the selection bounds, else all | 0; phase follows image coordinates | the pattern, at most 512 × 512 | any |
| pattern fill with `flood` | the flood itself is `TiledFlood` (connected region, tile by tile), then as above | | | flood first |

Laws tested in both languages: tile-wise equals whole image. TypeScript runs it through `EncodeJob` / `EditJob` / `ReadJob` over real blobs, Rust over the windows of `tile-cover`. Cancel is stopping between two tiles; progress is tiles done of `tiles().len()`.

Also tested: quick mask equals the existing alpha brush; symmetry `none` equals the existing brush.

Third-party references of the TypeScript twins: `sharp` (tile cover, quick mask stroke geometry and blend, SVG mirror and rotation, repeated and magnified pattern), `mathjs` (sector turns), `gl-matrix` (view transform), `ajv` (schemas).

## What mounting needs

### Quick mask
- A config operation in the editor session that holds the plane while painting and writes `planeSelection` on release; a tool toggle, shortcut, terminology (EN "Quick mask", DE "Schnellmaske").
- Both canvas hosts draw `quickMaskOverlay` per tile.
- **Span budget, settled by part A of the tile switch** (`notes-tiles-switch-part-a-2026-12-23.md`): a soft edge makes one span per coverage step. A pixel edit states `selection` (at most 512 runs) or `selectionMask` (the reference line of a tiled mask of the target's extent, alpha is coverage), never both. The quick mask author sends the mask above 512 runs: from spans with `MaskJob` (`🪄️materialize/🎯️selection`), or the painted mask itself. The session's `PixelLayerSelectionV1` admits 65,536 spans; a selection above that must be held as the mask reference.
- **Fit of the pure part, checked 2026-12-23: nothing to change.** A stroke changes a local selection, not the document, so its schema states no `selection` or `selectionMask`; `paint` works on a coverage window wherever the bytes come from. A mask of `[0, 0, 0, coverage]` texels painted tile by tile through `EditJob` got the same reference as `EncodeJob` on the whole painted plane and on the plane of its `planeSelection` spans (TypeScript, 400 × 300 fixture stroke over an empty and a partial base, 13,181 and 13,661 runs; `bun test` of the folder: 10 pass). The Rust `MaskJob` writes the same texel form (read, not run). Layer masks are normalised white, selection masks from `MaskJob` black: only alpha is read, but the reference differs, so do not mix the two where references are compared.
- `planeSelection` answers `null` for everything selected and `[]` for nothing selected; check that the editor reads `[]` as nothing, not as no selection.

### Symmetry
- `symmetry` in the `paint-stroke` schema, diff, text and binary codecs; footprint from `touched_tiles`.
- `🪄️materialize`: either a `symmetry` on the stroke action or a new action (next free intent tag is 11: `u8` kind, count or axis, `u8` mirrored, two doubles of the centre); `region` becomes the bound of the copies' boxes, the writer's other tiles stay `None`.
- One tile currently walks all segments of all copies (up to 64). For long strokes the job has to feed chunks of `2048 / copies` points and keep the strongest painting per pixel, the law `🖌️stroke` already uses.
- UI: kind, axis, count, mirrored, centre handle; symmetry guides; the same copies in the live preview.

### Pattern fill
- Leaf `fill-pattern` (intent and witness as part A of the tile switch); `references()` must name the pattern root; the pattern image is a second value like `StrokePart`'s original.
- A pattern pool or "define pattern from selection", at most 512 × 512.
- Kernel call per tile with the coverage `🎯️selection` already yields.

## Rotating the view

### Law

`screen = R(θ) · (document − camera) · zoom + viewport / 2`, logical pixels, y down, θ in degrees `0..360`, positive clockwise. `det = zoom²`, so never mirrored. At θ = 0 it is `screenToWorldLogical` / `camera::screen_to_world` (tested). Quarter turns are exact. The device pixel ratio multiplies outside, as today.

`contentAffine` is in `setTransform` order. `visibleBounds` is the culling rectangle (larger than what is shown off the quarters: a turned view loads up to twice the tiles at 45° for a square viewport). `screenBounds` is the repaint rectangle. `hitsPoint` keeps handle radii in screen pixels.

### Mounting (for the session that owns the canvas host)

1. `Camera` in `📷️camera/🦀️.rs` and `CanvasCamera` in `📐️Canvas2dHost/📷️camera-math` gain `degrees`; their conversions, `camera_content_affine`, `wheel_screen`, `content_coverage`, `fit_camera` move to this law. One camera, no second path.
2. Pinch: the recognizer also reports the twist; `anchoredView(anchor = pinch centre)` applies zoom and turn together.
3. Wheel plus modifier, a reset action and typed angle for keyboard and screen reader users; snapping to 15° belongs to the gesture, not to this math.
4. Every pointer position goes through `screenToDocument`: brush, selection shapes, transform handles, picking, text placement.
5. Overlays: marching ants, brush outline, snapping guides, transform handles are drawn in screen space from `documentToScreen`. The DOM text editor needs a CSS `rotate`. Rulers show document axes only at quarter turns; off the quarters hide them or label along the turned axes.
6. Sampling: off the quarters images need a smoothing filter; at quarter turns and integer zoom keep nearest, and round the translation to whole device pixels.
7. Stroke direction, gradients, symmetry axes and patterns stay in document space and need no change.
8. Persist `degrees` with the local viewport only; peers' views are unaffected. Presence cursors stay document points.

## Open points

- No Rust compiled or run; the Rust laws are unproven.
- The Rust stroke kernel takes no pen pressure (`✍️editing` has none yet), so both twins here ignore it. Once strokes carry a pen, quick mask and symmetry take `segment_coverage` from `🖊️pressure`.
- No `.graphql` / `.proto` beside the new JSON schemas.
- No `📋️project.json`, `📋️build-owners.json` row or `package.json` export; the repo's taxonomy laws were not run over the new folders.
- Shift drag constraint for painting (straight horizontal or vertical stroke while dragging with Shift) exists in neither host; today a Shift press draws the straight line and dragging on continues freehand (`keyboard-lines.patch`). Third-round item, not built.
