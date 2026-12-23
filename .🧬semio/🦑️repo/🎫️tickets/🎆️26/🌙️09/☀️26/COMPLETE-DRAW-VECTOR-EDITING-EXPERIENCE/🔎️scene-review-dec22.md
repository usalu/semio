# Compile-by-reading review: crates below the editor (2026-12-22)

Nothing was compiled, type-checked or run. Most checks were scripted over the whole drawing tree; few files were read completely.

## Open defects (sent to their authors)

| Owner | Place | Defect |
| --- | --- | --- |
| a969bc9b6b52bc729 | Rust PDF `🧵️write/🦀️.rs` (`fn stops`, shading match), SVG `🧵️write/🦀️.rs` ~123-124 | `ConicGradient`/`Pattern` fills reach `_=>unreachable!()`: exporting them panics |
| a969bc9b6b52bc729 | TS SVG `🧵️write/🟦️.ts` | every non-solid fill treated as linear/radial: type error and wrong output for conic/pattern |
| a969bc9b6b52bc729 | both SVG writers, PDF writer | stroke `paint` ignored: gradient strokes export as the flat `color` |
| a969bc9b6b52bc729 | `✨️replace-layer-compositing/{🦠️mutation,↩️inverse}/🟦️.ts` | import depth one `../` too many |
| aa3cfb07400378c9a | `🧵️replace-text-path/{🦠️mutation,↩️inverse}/🟦️.ts` | same import depth error |
| aa3cfb07400378c9a | `📝️update-text/🧪️tests/🔬️unit/🦀️.rs:12,27` | `update_text` called with 4 arguments, takes 5 |
| ade985947885aad60 | SVG import `📄️document/🦀️.rs:130` | `StrokeStyle` literal lacks `paint` |
| a048ca7313a2124d7 | `🖌️drawing-session/🦀️.rs:614` | `DrawingGesturePreview` literal lacks `outlines` |
| a73f84afe2ec5b1e0 | canvas window config `🦀️.rs:474`, node-laws `:312`, properties menu test `:9` | literals lack new fields |

## Uncertainties

- The dependency name `store` is flagged by the Cargo check in every crate; assumed to be a workspace alias, not verified.
- Companion `*_tests` crates were treated as all-test.
- Several `.rs` files are not mounted by any `mod`; they predate today or are `include!`d. Not verified one by one.
- Method arity could not be checked for common names (`get`, `extend`, `replace`, …).
- Not checked at all: ownership and lifetimes, borrow errors, trait bounds, integer type mismatches, unused-item lints, TS strictness beyond the places named above.

## Fixed here

- `🧮️geometry/🔭️view/🧪️tests/🔬️unit/🟦️.ts`: fixture import depth.
- `🎬️scene/🎀️decoration/🦀️.rs`: a decorated gradient stroke was outlined with the flat colour; it now fills the outline with `stroke.paint` when present. The TS twin keeps `color`, because `PathRasterStroke` in TS has no `paint` member: gradient strokes are not rendered by the TS scene (schema/effects owner).

## Scripted checks that came out clean

- Module mounts and `#[path]` targets, dependency cycles, missing Cargo dependencies (except `store`) across 43 draw crates.
- `include_str!`/fixture paths and TS relative imports (except those above and generated `.js`).
- Exhaustiveness of `match` over local enums: one miss (`LibertinusSerif` in scene text), fixed by its author during the review.
- Struct literals for missing fields: only those listed above (the `flattened_layer_body_tree!` hits are macro false positives).
- Arity of functions whose signature changed since HEAD: only `update_text`.
- Already resolved on recheck: SVG import module mounts, SQLite `path`/`italic`, region Outline Stroke (now uses `DecorationJob`), `PathRasterInput` test literals.

## Coverage

Read completely: none beyond the small decoration/test files of my own package. Everything else was checked by script or by excerpt. Files still being edited may have changed after their check.

## Second pass: complete reading of the riskiest new files (2026-12-22)

Still by reading only. Nothing compiled, type-checked or run.

### Found

| Owner | Place | Defect |
| --- | --- | --- |
| afadb27e96d331104 | `🧲️snapping/🦀️.rs:103` | `extend_lines` pushes `SnapRun` into `Vec<Arc<SnapRun>>`: does not compile |
| afadb27e96d331104 | `🧵️mounted/🧲️candidates/🦀️.rs` `advance` | when the budget ends exactly at a path node start, its box candidate is indexed twice |
| a048ca7313a2124d7 | `🪡️region-operations/🟦️.ts:40` | constructor parameter property, rejected by `erasableSyntaxOnly` |

No other defect found. Nothing was edited in this pass.

### Read completely

- Rust: `〰️fitting`, `🌟️generators`, `🖌️brush`, `🧽️eraser`, `🧲️snapping`, `🖊️pen`, `🎀️decoration`, `🪡️region-operations`, `📝️text/📐️typography`, `🧵️mounted/🧲️candidates`, `🧵️region-job` with `🧽️erase`, `🔤️glyph-outline`, `🪡️paths`, `🎯️tool-context`.
- TypeScript: `〰️fitting`, `🌟️generators`, `🖌️brush`, `🧽️eraser`, `🧲️snapping`, `🖊️pen`, `🪡️region-operations`, `📐️typography`, region job, paths.

### Not covered

- TS `🎀️decoration` was not re-read in this pass (own package, written today, never type-checked).
- Callee signatures in framework crates (flatten, stroke outline, Boolean jobs, retirement macros) were taken as the call sites use them, not opened.
- TS types of `@semio-tech/framework` packages were not opened.

## Third pass: framework signatures, remaining files, defect recheck

Nothing was compiled or run.

### Defect ledger

| Defect | State |
| --- | --- |
| Rust SVG/PDF writers hit `unreachable!()` on conic and pattern fills | fixed: both return an export error; real output still open (a38dfb3755ffdd9a3) |
| TS SVG writer treats every non-solid paint as linear/radial | fixed: throws for other kinds |
| Gradient stroke paint in SVG export | fixed (Rust and TS write `stroke.paint`) |
| Gradient stroke paint in PDF export (Rust) | **open**: the stroke is written with `stroke.color` (a38dfb3755ffdd9a3) |
| Gradient stroke paint on the TS canvas (`PaintedPathStroke` has no `paint`) | **open** (effects owner) |
| `replace-layer-compositing` and `replace-text-path` TS import depth | fixed |
| `update_text` test arity | fixed |
| SVG import `StrokeStyle` without `paint` | fixed |
| SVG import flattens gradient strokes to the first stop | fixed: kept as `stroke.paint` |
| `DrawingGesturePreview` without `outlines` | fixed |
| Editor struct literals (window config, `ExportDocument`, menu test) | fixed |
| `extend_lines` pushed `SnapRun` into `Vec<Arc<_>>` | fixed |
| Duplicate box candidate at budget 0 | fixed |
| Region operations TS1294 | fixed per author, not typechecked |
| SVG import TS imported a missing `parseEditableSvgPathPrefix`; Rust twin imported missing `path_data_prefix`/`points_prefix` | fixed by ade985947885aad60 |
| `DrawingImageBody` literals without `crop` (SVG import, image-import publication), `ImportImage` test without `x`,`y` | with ad844b0f1cd5f98ae (via coordinator) |

### Fixed here

- `📤️export-document/🧵️export/🦀️.rs`: exporting a selection funded `capacity_bytes` of twice one id while `try_reserve` grows the list to 4 or more slots, so `consume_retained` would refuse the step. The first step now reserves all slots exactly and demands that amount. Run `🧵️export/🧪️tests/🔬️unit/🦀️.rs`.
- `🎀️decoration/🧪️tests/🧫️fixtures/🔣️.json` "end arrow": (82,11) lies inside the chevron barb (y 6.5..16.5 at x=82), so it is now asserted painted; the notch is tested at (78,7). Geometry unchanged in both languages.

### Checked, no defect found

- Existence and dependency of every `semio_framework*` path the draw diff adds, following `pub use` re-exports.
- `keybinding_with_args`, `Canvas2dScene::base`, font run and paragraph cursor signatures, `InteractionState.selection`.
- wgpu host: chord key (`ui_host` re-export, both targets), recent colours and swatch cells, pinch and wheel, space-held pan exports, pen `pressure` wire keys.
- Read completely: SVG import `📄️document` (Rust), `🎨️style`, `📢️report`, `🧾️source`; scene `🔤️text` (Rust); `🧵️mounted` with `🚧️excess`; both new mutations; `📤️export-document` Rust; TS decoration.

### Not covered

- The TS twin of SVG import and of the text job were not re-read.
- Job grant and publication contract internals behind existing call sites were not re-derived; only calls added today were compared.
- wgpu context menu code was not read line by line.

## Fourth pass: code written after the third pass (read only, nothing compiled or run)

### Failures
| Finding | State |
| --- | --- |
| Interaction crate called `editor_commands::edit_selection::text_path` (dependency cycle) | Fixed by aa3cfb07400378c9a; predicates now in `selection_actions` |
| Transform panel imported `editor_commands::edit_selection::panel` (same cycle) | Fixed by a0b6fe82d97355bb7; rechecked by reading |
| Publication-authority fixture lacked `presence` on the 7 canvas gesture routes | Fixed here |
| `PreparedSceneNode` literal in the latency bench lacked `crop` | Fixed here |
| `ImportImage` literal in the publication test lacked `x`, `y` | Fixed here |

### Cargo.lock entries that must change
Only `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.lock`; every package is already listed, only edges are added:
- `…-drawing-editor`: `semio-s-artifact-draw-drawing-read`
- `…-drawing-editor-tool`: `semio-ui-scene`
- `…-drawing-read`: `semio-framework-io-base64`, `semio-framework-pixels`

Today's draw `Cargo.toml` changes match the imports (no missing dependency found). `🖍️draw/🏭️bridge/Cargo.lock` also differs from its manifests; most of it is optional dependencies and was not judged.

### Checked by reading, no defect found
Image crop (schema, canonical JSON, geometry, SQLite table and both directions, raster `Window` lease); `DrawingTextPath` model, pick depth, id index; `editSelection` / `fitArtboardToDrawing` / `setArtboardSize` region routing, id lists, contracts, proofs; `editPath` handler; erase `publish`; canvas layer chunks and `keyed_layers_carrier`; all publication-authority ids, lanes and migrated classifications.

### Not settled
- `🔤️text/🦀️.rs` and `📋️prepare/🦀️.rs` were being edited during the pass: `SceneTextPath.matrix`/`segments` are declared as filled by text resolution, which keeps them in its own state instead. Owner to confirm.
- `IdIndex` is mounted but not used yet.
- wgpu and React `image.crop` (fractions of the asset, wire struct, quad signature) read: no defect found.
