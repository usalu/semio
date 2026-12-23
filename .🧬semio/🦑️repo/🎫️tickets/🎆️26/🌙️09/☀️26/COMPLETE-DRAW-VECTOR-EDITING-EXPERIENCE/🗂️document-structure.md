# 🗂️ Draw document structure: artboards, symbols, images, guides

Design dated 2026-12-22. `S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `E` = `S/✏️editor`.

## Records

`DrawingSnapshot` loses `artboard?` and gains three ordered lists (absent on the wire means empty):

| Field | Record |
| --- | --- |
| `artboards` | `DrawingArtboard {id, name, x, y, width, height, background?: [r,g,b,a]}` |
| `symbols` | `DrawingSymbol {id, name, children: DrawingLayerNode[]}` |
| `guides` | `DrawingGuide {id, axis: "x" \| "y", position, locked}` |

New layer kind `instance`: `{…DrawingLayerBase, symbolId}`. New image field `crop?: {x, y, width, height}` in asset pixels.

The former canvas size becomes one artboard: `{id:"artboard-1", name:"Artboard 1", x:0, y:0, width, height}` without background. Fixtures and examples are rewritten by hand. No reader accepts `artboard`.

## Events

Each user action is one edit (one undo step). Every inverse is read from the base state.

| Event | Payload | Inverse | Replay rule |
| --- | --- | --- | --- |
| `create-artboard` | `artboard, index` | `delete-artboard` | duplicate id refused; index clamped |
| `delete-artboard` | `artboardId` | `create-artboard` at old index | missing: error |
| `move-artboards` | `artboardIds, dx, dy` | negated offset | relative, composes; missing ids skipped |
| `set-artboard-frame` | `artboardId, x, y, width, height` | old frame | last writer wins |
| `rename-artboard` | `artboardId, name` | old name | last writer wins |
| `set-artboard-background` | `artboardId, background?` | old colour | last writer wins |
| `reorder-artboard` | `artboardId, index` | old index | index clamped |
| `create-symbol` | `symbol, index` | `delete-symbol` | ids unique across document; cycle refused |
| `delete-symbol` | `symbolId` | `create-symbol` | refused while any instance refers to it |
| `rename-symbol` | `symbolId, name` | old name | last writer wins |
| `symbolize-layers` | `symbolId, name, layerIds, instanceId, parentId?, index` | `unsymbolize-layers` | moves the live nodes, keeping their ids, so concurrent edits of them still apply |
| `unsymbolize-layers` | `symbolId, instanceId, placements[{layerId,parentId?,index}]` | `symbolize-layers` | refused while another instance exists |
| `detach-instance` | `instanceId, assignments[{source,target}]` | `attach-instance` | assignments must cover the expanded subtree as it is at apply time, otherwise refused and the editor re-plans |
| `attach-instance` | `instanceId, symbolId` | `detach-instance` | replaces the detached group by an instance |
| `crop-image` | `layerId, crop?, width, height, offset:[dx,dy]` | old crop and size, negated offset | offset is in the image's local axes and applied to the current transform, so it composes with a concurrent move |
| `create-guide` | `guide` | `delete-guide` | duplicate id refused |
| `move-guide` | `guideId, position` | old position | refused when locked |
| `set-guide-locked` | `guideId, locked` | old flag | last writer wins |
| `delete-guide` | `guideId` | `create-guide` | refused when locked |

Instances use the existing `create-layer`, `duplicate-layer`, `delete-layer`, `reorder-layer`, `drag/rotate/scale-layers`, `set-layer-opacity` and blend events. `set-artboard` is removed.

Symbol editing needs no own layer events: layer ids are unique across `layers` and all symbol `children`, every layer lookup searches both, and `create-layer` accepts a symbol id as parent. All instances update because they render the one definition.

Replace image: `import-image-asset` then `update-image` (new key, same frame) and `crop-image` (centred cover crop of the new asset). Fit, fill and reset are `crop-image` events.

## Invariants and limits

- Coordinates finite within ±10 000 000. Artboard edges 1 to 1 000 000. Names 1 to 256 bytes.
- At most 256 artboards, 1 024 symbols, 1 024 guides. Zero artboards is valid; the UI then frames the content.
- The symbol reference graph (symbol → symbols instanced anywhere in its children) is acyclic. An event that would close a cycle is refused.
- Instance nesting at most 32; expanded node count of the whole drawing at most 100 000 (a symbol that instances another twice doubles it).
- `crop` lies inside the asset, is at least 1×1 pixel, and is absent when it equals the whole asset.
- Boolean operands must be in the same scope (the same symbol, or the layer tree).

## Behaviour

### Artboards
Layers are not children of artboards. A layer belongs to the topmost artboard that contains the centre of its world bounds. This avoids reparenting on every move and the conflicts that come with it.

- Canvas: backgrounds paint in list order under all layers; no background shows the editor paper, which is never exported. Name and size label above each frame.
- Artboard tool: drag on empty canvas creates (Shift square, Alt from centre); drag inside moves the artboard with the unlocked top-level layers fully inside (Alt leaves artwork); eight handles resize; Delete removes the artboard only; `mod+d` duplicates artboard and contained layers beside the rightmost artboard.
- Picking: other tools click through backgrounds.
- Panel: a list above the layers with rename, reorder, background, preset, delete. Presets carry EN and DE names.
- View: fit artboard (active one), fit all artboards. The active artboard is local ephemeral state.
- Export: `artboards: Vec<String>` in `ExportOptions` (empty: all content). PNG and SVG give one file per artboard, PDF one file with one page per artboard. An artboard background paints behind its page; without one the `transparent` flag decides. `selection` wins over `artboards`.
- Clipboard: artboards are not part of the layer clipboard.

### Symbols
- Create from selection (same parent): `symbolize-layers`; the instance takes the topmost position, identity transform.
- Place: from the symbols list by click or drag, `create-layer`.
- Edit: double-click an instance or "Edit symbol". The canvas shows the symbol's children in its own space, other content dimmed; Escape leaves. Local ephemeral state.
- Canvas and picking: an instance is one object; transform handles, opacity and blend apply per instance.
- Panel: instance rows have no disclosure and carry the accessible name "<name>, instance of <symbol>".
- Export: expanded. SVG may use `<symbol>`/`<use>` once the importer reads them back.
- Clipboard: the packet carries the referenced definitions transitively. On paste, an equal existing definition is reused; a different one with the same id gets a new id.
- Performance: one prepared plan per symbol and revision, reused by all instances.

### Images
- Crop mode: double-click an image. The whole asset shows dimmed, the frame has eight handles; dragging the inside pans the picture. Enter commits one `crop-image`, Escape discards.
- Fill: crop to the frame's aspect, centred. Fit: whole picture, frame shrinks inside the old one, centred. Reset: whole picture at one unit per pixel, top left kept.
- Embedding is unchanged (decoded samples in `assets`).

### Guides
- Drag from the top ruler gives a horizontal guide (`y`), from the left ruler a vertical one (`x`). Dropping on a ruler removes it. Shift snaps to whole units.
- Shared and persisted; visibility and "lock all here" are local window configuration, the per-guide lock is shared.
- Guides are candidates of the existing snap index and are never exported or copied.

## Multi-user

Events are totally ordered; each is checked against the state at its position. A concurrent delete turns a later edit of the same object into an error on that event only. Two concurrent symbol edits that together would form a cycle: the second is refused. Delete symbol against a concurrent placement: whichever is later is refused. Undo of a user's edit never removes another user's later work, except that last-writer-wins fields return to the value before this user's edit.

## Scale

Artboard membership and artboard export selection walk layers in chunks of 4 096 per job step and are cancellable. Guide hit tests are linear over at most 1 024. Symbol expansion is counted before admission. Note: the current export producer admits 1 024 scene nodes (`DocumentSceneLimits`), far below 10 000 layers; that limit is independent of this work and stays open.

## Modules prepared without the schema

`S/🧬️schema/🧮️geometry/`: `🖼️artboards`, `📏️guides`, `✂️crop`, `🔣️symbols`, each with Rust, TypeScript twin, shared fixture and tests.

## State on 2026-12-22, after the schema became free

### Failures and unverified
- **The persisted schema pass is not started.** No record, event or twin for artboards, symbols, guides or `crop` exists; artboards, crop, guides and symbols are not usable.
- Reason: `artboard` to `artboards` alone reaches about 70 source files, among them the hand-written resumable diff, apply, inverse, digest and SQLite code, plus about 105 JSON fixtures that mention it. Nothing Rust can be compiled here (test hold), so a partly done pass would leave the shared tree unbuildable for everyone. It needs an owner with a compile window, one record family at a time: `crop`, then `artboards`, `guides`, `symbols`.
- The image size change below is written, never compiled, and its test has not run.

### Done
- Geometry modules `🖼️artboards`, `✂️crop`, `📏️guides`, `💠️symbols` under `S/🧬️schema/🧮️geometry/` with Rust, TypeScript, tests and fixtures; `SnapIndex::extend_lines` / `extendSnapIndexLines`. The editor does not call them, except the two below.
- With one image selected, the properties panel offers "Reset to Original Size" / "Auf Originalgröße zurücksetzen" and "Restore Proportions" / "Seitenverhältnis wiederherstellen" (one undo step each, locked layers excluded). They use `patchLayers` fields `imageReset` and `imageProportions` and the existing `update-image` event; the top left corner stays.
- Import paths of the compositing mutation TypeScript twins repaired.

### Left
1. Schema pass as above (records, events, limits, fixtures; see the tables in this file and `🧬️schema-field-checklist-dec22.md`).
2. Editor, rendering, export, canvas rulers as in the behaviour section. `ExportOptions.artboards: Vec<String>` is agreed with the file-exchange work; `selection` wins.

## State after the crop family (2026-12-22)

Done, not compiled, no test run: `crop` on the image body (`x,y,width,height` in asset pixels) through model, schemas, `update-image` (whole-value: an absent crop clears it), diff, apply, retained apply/decision/inverse, digests, validation, SQLite, text grammar, clipboard, scene, canvas host (unit-fraction `image.crop`; framework 2D host TS and wgpu), PNG raster (framework `RasterSourceLease::Window`), SVG and PDF export, layout interchange literals. Inspector: crop left/top/width/height, fill frame, restore proportions, reset.

Not done:
- Cropping on the canvas (handles, pan). Needs a `DrawingGrab::Crop` in `✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down` (`🎯️tool-context`, `🛠️canvas-tool`, `🖌️drawing-session`, `🧲️snapping` match arms), two leaves per handle drag (`update-image` + `update-layer-transform`, offset from `🧮️geometry/✂️crop`), and a live preview of the crop, which the gesture preview cannot express yet.
- SVG import does not read the nested `<svg viewBox>` that export writes back into a crop.
- Raster output rounds the crop to whole asset pixels; SVG and PDF are exact.
- The layout plugin's use of draw images ignores the crop.

Guides: not started (needs new document field plus add/move/remove/lock leaves, so new mutation kinds in every closed list). Symbols: a new `instance` layer kind is not additive; it waits with the artboards.

## Artboards pass: files and changes (2026-12-22)
210 files under `✏️s/🔌️plugins/🖍️draw` mention the artboard (grep; a mention is not always an edit). Do it in one go, only with a working compile. `⋯/` is `🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/`.

### Model, schemas, diff, validation (36)

replace `artboard: Option<DrawingArtboard{width,height}>` by `artboards: list of {id,name,x,y,width,height,background?}`; diff field becomes add/update/remove/reorder entries; remove the old type and its parsers.

- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/🔮️oracle.mjs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/🧪️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🌱️minimal/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔗️.graphql`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🛰️.proto`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔗️.graphql`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔗️.graphql`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🛰️.proto`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧳️retained/✋️transforms/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🧳️retained/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🩹️apply-delta/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🛰️.proto`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/📏️arrangement/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🔭️view/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🔭️view/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/🧪️preparation.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/🧪️preparation.ts`

### Host (digest, footprint, candidate step, store) (2)

hash/measure/clone every artboard row; new mutation arms.

- `artifacts/🖍️drawing/🔨️modules/🏠️host/🧰️owned/🔏️digest/🧾️mutation-digest/🦀️.rs`
- `artifacts/🖍️drawing/🔨️modules/🏠️host/🧰️owned/🪜️candidate-step/🦀️.rs`

### Mutation leaves (11)

delete `change-artboard`(-like) leaf; add create/update/delete/move-artboard leaves with inverse, diff, schema, fixtures.

- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🖼️artboards/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🖼️artboards/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧬️schema/🧬️mutations/🖼️set-artboard/↩️inverse/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧬️schema/🧬️mutations/🖼️set-artboard/↩️inverse/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧬️schema/🧬️mutations/🖼️set-artboard/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧬️schema/🧬️mutations/🖼️set-artboard/🔺️diff/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧬️schema/🧬️mutations/🖼️set-artboard/🔺️diff/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧬️schema/🧬️mutations/🖼️set-artboard/🦠️mutation/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧬️schema/🧬️mutations/🖼️set-artboard/🦠️mutation/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧬️schema/🧬️mutations/🖼️set-artboard/🧪️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧬️schema/🧬️mutations/🖼️set-artboard/🧬️schema/🔣️.json`

### Import, text grammar, binary, SQLite (8)

SVG/PDF import makes the first artboard; grammar gets a repeated artboard record; `draw_artboard` gains id, ordinal, name, x, y, background.

- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🅰️.g4`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/📖️.grammar.semio`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🔤️.ebnf`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/🔺️diff/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`

### Export (2)

ExportOptions gets `artboards: Vec<String>` (selection wins); one SVG/PNG/PDF page per artboard, clipped to it, with its background.

- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs`

### Editor (20)

artboard tool (create/move/resize/duplicate/delete/reorder), presets with EN/DE names, fit view, inspector section, commands, manifest, terminology, proof catalog, canvas chrome.

- `artifacts/🖍️drawing/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down/🧲️snapping/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config/🧬️schema/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config/🧬️schema/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔭️view-window/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🖼️artboard/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/💾️store-preparation/🏭️member/🧪️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📋️clipboard/🧵️job/🎨️svg/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🎚️transform/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🔍️properties/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖥️play-app/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🛂️manifest/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs`

### Scene (10)

view bounds use the union of artboards (`🧮️geometry/🖼️artboards`); paint backgrounds below the layers.

- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/👁️view/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/👁️view/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🔍️trace/🧬️schema/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/📃scene-json-source/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/📐artboard-work/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/🖼framing-work/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/🖼️publication/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/🦀️.rs`

### Other references (6)

read each and switch to `artboards`.

- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🏭️generator/🧩️json/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/🎬️demo/🗣️.dsl.semio`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🖼️assets/📄️blank/🗣️.dsl.semio`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🔮️oracles/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🦀️.rs`

### Tests (30)

update expectations to the new shape.

- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧪️tests/🔬️unit/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️snapping/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit-2/🔷️node-laws/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🎛️selection-laws/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🖼️canvas-laws/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧬️prelude/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🧪️tests/🔬️unit/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/drawing-genesis.fixture.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🐘️pdf-scale/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🖼️demo-default/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/📦️owned/🧪️tests/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️unit/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🪪️mutate-drawing-1-any-metadata/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/🧪️tests.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/✅️validation/🧪️tests.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🔤️text/🧪️tests/🎨️corpus/corpus.test.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🔤️text/🧪️tests/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/📃scene-json-source/🧪️tests/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🔬️unit/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🔭️view/🧪️tests/🔬️unit/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧮️geometry/🔭️view/🧪️tests/🔬️unit/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧵️vector/🧪️tests.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🪪️mutate-drawing-1-metadata/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧬️schema/🧬️mutations/✏️update-path-geometry/🧪️tests/🔬️unit/🟦️.ts`

### Fixtures and examples (85)

hand-edit: `"artboard":{width,height}` becomes `"artboards":[{id,name,x:0,y:0,width,height}]`; no migration script in the tree.

- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/✂️selection/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔭️view-window/🧪️tests/🧫️fixtures/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🦀️.rs`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🧫️fixtures/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🟦️.ts`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧮️geometry/📏️arrangement/🎯️target.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧪️tests/🧫️fixtures/🧮️geometry/🔭️view/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🌓️set-layer-blend-mode/➡️after.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🌓️set-layer-blend-mode/⬅️before.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/✨️replace-layer-compositing/✨️clips/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/✨️replace-layer-compositing/✨️clips/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/✨️replace-layer-compositing/✨️clips/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🌀️set-layer-fill-rule/🌀️evenodd/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🌀️set-layer-fill-rule/🌀️evenodd/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🌀️set-layer-fill-rule/🌀️evenodd/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🌓️set-layer-blend-mode/✖️normal/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🌓️set-layer-blend-mode/✖️normal/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🌓️set-layer-blend-mode/✖️normal/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🌫️set-layer-opacity/🌫️dims/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🌫️set-layer-opacity/🌫️dims/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🌫️set-layer-opacity/🌫️dims/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🎨️replace-layer-fill/🌈️solid/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🎨️replace-layer-fill/🌈️solid/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🎨️replace-layer-fill/🌈️solid/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/📝️update-text/📝️edit-caption/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/📝️update-text/📝️edit-caption/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🖊️replace-layer-stroke/🖊️adds/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🖊️replace-layer-stroke/🖊️adds/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🖊️replace-layer-stroke/🖊️adds/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🧩️set-group-isolation/🧩️pass/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🧩️set-group-isolation/🧩️pass/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🧩️set-group-isolation/🧩️pass/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🧵️replace-text-path/🧵️follows/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🧵️replace-text-path/🧵️follows/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🎨️style/🧪️tests/🧫️fixtures/🧬️mutations/🧵️replace-text-path/🧵️follows/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🏷️rename-layer/➡️after.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🏷️rename-layer/⬅️before.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🔒️set-layer-locked/➡️after.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🔒️set-layer-locked/⬅️before.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/✏️rename-layer/✏️renames/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/✏️rename-layer/✏️renames/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/✏️rename-layer/✏️renames/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/👁️set-layer-visible/🙈️hides/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/👁️set-layer-visible/🙈️hides/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/👁️set-layer-visible/🙈️hides/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/🔒️set-layer-locked/🔒️locks/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/🔒️set-layer-locked/🔒️locks/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/🔒️set-layer-locked/🔒️locks/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/🖼️set-artboard/↔️resize/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/🖼️set-artboard/↔️resize/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🏷️metadata/🧪️tests/🧫️fixtures/🧬️mutations/🖼️set-artboard/↔️resize/🦠️mutation/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/✋️drag-layers/✋️drags-a-child/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/✋️drag-layers/✋️drags-a-child/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/✋️drag-layers/✋️drags-a-child/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/✏️update-path-geometry/✏️reshape/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/✏️update-path-geometry/✏️reshape/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/✏️update-path-geometry/✏️reshape/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/📍️drag-path-points/📍️drags/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/📍️drag-path-points/📍️drags/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/📍️drag-path-points/📍️drags/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/📐️scale-layers/📐️doubles/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/📐️scale-layers/📐️doubles/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/📐️scale-layers/📐️doubles/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🔀set-layer-boolean/➖️union/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🔀set-layer-boolean/➖️union/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🔀set-layer-boolean/➖️union/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🔄️update-layer-transform/📐️translates/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🔄️update-layer-transform/📐️translates/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🔄️update-layer-transform/📐️translates/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🔍️update-layer-trace-params/🔍️sharpens/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🔍️update-layer-trace-params/🔍️sharpens/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🔍️update-layer-trace-params/🔍️sharpens/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🧭️rotate-layers/🧭️quarter-turn/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🧭️rotate-layers/🧭️quarter-turn/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🔀️transform/🧪️tests/🧫️fixtures/🧬️mutations/🧭️rotate-layers/🧭️quarter-turn/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/➕️create-layer/➕️appends/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/➕️create-layer/➕️appends/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/➕️create-layer/➕️appends/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/📋️duplicate-layer/🚫️rejects/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/📋️duplicate-layer/🚫️rejects/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/📥️import-image-asset/➕️adds/🔺️diff/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🔃reorder-layer/⬆️moves/📸️snapshot/➡️after/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🔃reorder-layer/⬆️moves/📸️snapshot/⬅️before/🔣️.json`
- `artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/🔃reorder-layer/⬆️moves/🔺️diff/🔣️.json`

## Crop on the canvas, cropped SVG import, layout crop (2026-12-22)

Failures and unverified first:

- Guides are not started: document field, `create/move/delete-guide`, `set-guide-locked`, ruler drag, show/hide. Snapping (`extend_lines`) and geometry exist.
- Nothing is compiled or run, TypeScript included.
- The crop mode has no notice telling the author Enter applies and Escape discards, and no resize cursors.
- The crop preview draws the dimmed whole picture over the frame; a translucent image looks slightly denser there while cropping.

Done: double-click, Enter or the inspector's "Crop on Canvas" enters; eight handles and panning; press outside, double-click or Enter commits one transaction (`update-image`, plus `update-layer-transform` when the corner moved); Escape discards. SVG import (Rust, TS) reads a nested `svg` window around one stretched image as a crop. The vector source carries `crop`, and the layout composition embeds only the shown pixels.

Tests: `S/✏️editor/🧪️tests/🔬️crop-canvas/🦀️.rs` (fixture `🧫️fixtures/✂️crop-canvas/🔣️.json`, mounted by `🔬️canvas-tool`), SVG `📄️document` feature row `cropped-image-window`.

## Crop leftovers (2026-12-22)

Failures first: guides are still not started. Nothing below is compiled or run. Resize cursors work in the React canvas host only (`📐️Canvas2dHost/🖱️cursors`); the wgpu host ignores the meta field `cursors`.

Done: a hint under the crop frame (EN/DE) and `cursors` zones on the canvas meta layer for the eight handles.

## Crop leftovers (2026-12-22)

Failures first: guides are still not started. Nothing below is compiled or run. Resize cursors work in the React canvas host only (`📐️Canvas2dHost/🖱️cursors`); the wgpu host ignores the meta field `cursors`.

Done: a hint under the crop frame (EN/DE) and `cursors` zones on the canvas meta layer for the eight handles.

## One model form for authored numbers in TypeScript (2026-12-22)

Failures and unverified first:

- Nothing is run or type-checked.
- There is no TypeScript text codec for Draw (`📝️text/📸️snapshot/🟦️.ts` is only a type alias), so the chain test has no text-form step. Rust must cover it.
- The TS mutation twins still edit wire documents (plain numbers), as they already did for `width` and `size`. Applying one to a typed model would put plain numbers into it.
- Older TS tests that feed plain compositing or text path values to `parseDrawingLayerNode` or `parseDrawingDiff` now fail and must lift them with `drawingWords`.

Form: wire (JSON schema, mutations, fixtures, Rust serde) keeps plain numbers and needs no change; the TS model and diff hold Binary64 words. `🧬️schema/🔢️words` converts and admits through the wire parsers. Brought to words: compositing, crop, typography, text path offset (guard, types, diff, validation, SQLite, scene preparation, SVG importer, patch comparison). Stroke paint, miter limit, dash offset, conic and pattern were already words.

Rust: field names match; no existing Rust needs to change. After the first compile, add a Rust test that reads `S/🧪️tests/🧫️fixtures/🧾️all-fields/🔣️.json` through SQLite, DSL text, clipboard and scene preparation.

## SQLite reader and admission test runner (2026-12-22)

Failures first: not rerun yet. Cause: the crop columns made `draw_image` 8 wide in DDL, writer and Rust `TABLES`, but the TS reader kept width 4, so every drawing with an image was refused. Only that table was off; all 39 names match the DDL order.

Done: the TS reader takes column names from `🗄️.sql` and reports table, row and column. `✅️validation/🧪️tests.ts` is the bun:test file itself (`🧪️tests.mjs` removed, package script and project entry updated).

Rust, after the first compile: its `TABLES` widths agree; `🦀️.rs:90` still refuses with one unnamed row error and should name table, row and column, or derive the widths from the DDL.
