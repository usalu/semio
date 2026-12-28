# 🎨️ Persisted colour and image-adjustment fields: design (2026-12-22)

## Open first

- **Nothing is written in the schema.** Accepted by the main session on 2026-12-22; order and extra rules in `🧭️schema-order-dec22.md` (this session owns batches 3, 4 and 6).
- `🧩️should-features-pure-parts.md` says swatch extraction uses an "existing document-swatch mutation". There is none: document swatches are derived (`fill/🖍️swatches`), never stored. Extraction therefore needs `swatchGroups` too.
- Counted sites a link on the paint touches in Rust: `Solid {` 72 in 40 files, `GradientStop {` 25, `StrokeStyle {` 22 (some are type definitions or patterns). Mechanical, but it reaches renderers, SVG import and the exporters. It should be one batch while no other batch is open.

## Records

| Where | Field |
| --- | --- |
| `DrawingSnapshot` | `swatchGroups: DrawingSwatchGroup[]` (absent on the wire means empty) |
| `DrawingSwatchGroup` | `{id, name, swatches: DrawingSwatch[]}` |
| `DrawingSwatch` | `{id, name, color: [r,g,b,a], global: boolean}` |
| `FillStyle::Solid`, `GradientStop`, `StrokeStyle` | `swatch?: string` beside `color` |
| `DrawingImageBody` | `adjust?: DrawingImageAdjust`, beside `crop?` |
| `DrawingImageAdjust` | `{brightness, contrast, saturation, hue, warmth, invert}`: integers −100..100, hue −180..180, `invert` boolean; absent when neutral. Translated to the existing integer effects of `🧰️framework/🔨️modules/🔲️pixels/🎛️adjust` (`curves`, `hueSaturation`, `colorBalance`), which already has a resumable job and twins; grayscale is saturation −100 |

**The resolved colour always stays in the layer.** `swatch` only remembers where it came from. No renderer, exporter, picker or raster job has to look anything up, and a document without the swatch list still draws correctly.

The link sits inside the paint, not beside it, so `replace-layer-fill` and `replace-layer-stroke` carry it: choosing another colour drops the link, and undo brings it back, without a second event.

## Events

Each user action is one edit. Every inverse is read from the base state.

| Event | Payload | Inverse | Replay rule |
| --- | --- | --- | --- |
| `create-swatch-group` | `group, index` | `delete-swatch-group` | duplicate id refused; index clamped |
| `delete-swatch-group` | `groupId` | `create-swatch-group` at old index, with the links it removed | removes every link to its swatches at replay time, colours stay; already gone: no change |
| `rename-swatch-group` | `groupId, name` | old name | last writer wins |
| `create-swatches` | `groupId, swatches[], index, links?[{layerId, slot, swatchId}]` | `delete-swatches` | ids unique in the document; a link is restored only if the slot still exists, is unlinked and has the swatch's colour |
| `delete-swatches` | `swatchIds` | `create-swatches` with the links it removed | removes every link at replay time, colours stay; missing ids skipped |
| `move-swatch` | `swatchId, groupId, index` | old place | index clamped |
| `rename-swatch` | `swatchId, name` | old name | last writer wins |
| `recolor-swatch` | `swatchId, color` | old colour | last writer wins; also rewrites `color` of every paint whose `swatch` is this id, at replay time, so a link made concurrently follows too |
| `set-swatch-global` | `swatchId, global` | old flag, with the links it removed | clearing the flag removes every link, colours stay |
| `adjust-image` | `layerId, adjust?` | old record | last writer wins |

### Links under concurrency

One function, `settle_paint_links(paint, swatches)`, runs on the paint of every event that carries paint (create, paste, duplicate, replace fill or stroke, style transfer and all undo inverses), when the event is applied:

- a global swatch with that id exists: the paint takes the swatch's current colour and keeps the link;
- otherwise: the link is dropped and the carried colour stays.

So no event fails because of a link, and the document never holds a link to a missing or non-global swatch, nor a linked colour that differs from its swatch. The validator refuses only stored documents that break this.

Shared fixture `paint-links-under-concurrency`, each pair in both orders:

| Events | Swatch event first | Paint event first |
| --- | --- | --- |
| `recolor-swatch` red to blue; `replace-layer-fill` red, linked | blue, linked | blue, linked |
| `delete-swatches`; `replace-layer-fill` red, linked | red, no link | red, no link |
| `set-swatch-global` false; `replace-layer-fill` red, linked | red, no link | red, no link |
| `recolor-swatch` to blue, then undo; `replace-layer-fill` red, linked | red, linked | red, linked |

Both orders give the same document in every row.

Recolouring many layers scans and rewrites a bounded number of layers per turn, reports progress and can be cancelled before it publishes. It stays one small event (`swatchId, color`), so its size does not grow with the layers.

## Limits

64 groups, 1 024 swatches per document, names 1 to 256 bytes, group ids and swatch ids unique across the document.

## Behaviour

- Clipboard: a pasted link survives only when the target document has a global swatch with the same id and colour; otherwise the colour stays and the link goes. SVG, PDF and the other exports write plain colours.
- Extraction from the selection creates one group with `create-swatch-group`, named by the user's language at that moment, which is then ordinary user text.
- Image adjustments are non-destructive: the asset is untouched. The adjusted pixels are derived by one resumable job per asset, crop and adjust record and cached by that key, so canvas, PNG, PDF and SVG use the same pixels.

## Not in the document

Outline view, pixel grid, colour-vision simulation and canvas rotation are window configuration on this device. Presentation mode is ephemeral. The unit preference and the interface scale are device preferences.

## Order

As fixed in `🧭️schema-order-dec22.md`: 1 artboards, 2 guides, 3 `swatchGroups`, 4 `swatch?` with `widthProfile?`, 5 corners, 6 `adjust?`. Batch 3 accepts only `global: false` swatches in its interface; the global switch appears with batch 4. Swatch extraction follows batch 3.

### Batch 4, agreed with "Draw: paths and tools"

- Field order in `StrokeStyle`: existing fields, `paint?`, `swatch?`, `widthProfile?`. No new event for the profile (it travels in `replace-layer-stroke`) and no swatch link on it.
- This session edits the shared schema files and every existing `StrokeStyle` constructor, tests included. The paths session supplies type, JSON schema fragment, validation and fixtures (`🧵️plan-width-profile.md`): 1 to 64 stops, an empty list is refused, no profile is the absent field.
- `StrokeStyle::decorated()` gets `|| self.width_profile.is_some()` in this batch.
- After batch 4 compiles, the paths session extends `S/🧬️schema/🎬️scene/🎀️decoration` (both twins), the width tool and the stroke inspector rows. This session leaves the decoration job alone.

`🧵️plan-width-profile.md` is final for batch 4 (draw-paths-tools, 2026-12-23); the hold is lifted. Compared: `🎨️plan-swatch-schema.md` reaches the same places. The PDF importer's literal gets `width_profile: None` and `swatch: None` from this session. Layers move to shared pages before the first schema batch, so every anchor of both plans is read again first.

Rules from `🧵️plan-width-profile.md` (read, not compiled), which is also the pattern for every place `swatch?` has to reach:

- **Append only.** A DSL field id is the position in the struct. `swatch` is declared after every existing field, on the stroke after `paint`; the same holds for `FillStyle::Solid` and `GradientStop`, where it follows `color`. Proto on the stroke: `swatch` 12, `width_profile` 13.
- **Today's bytes first.** Before the first edit, encode the stroke, solid fill and gradient fixtures with the unchanged tree and store the results as literals. This needs a run by the main session.
- Digest tags 256 to 259 belong to the profile; the three `swatch` fields take other free tags, checked in the digest source right before the edit.
- SQLite: `swatch` is a nullable column on the three paint tables, beside the new table `draw_stroke_width_stop`. Both change the database layout of every export, so they go in together.
- **Prove first:** the printed text form of a field that follows the `#[dsl(statements)] paint` block. Round-trip it before any grammar is written; both new stroke fields depend on it.
- One more construction site than the plan lists: the new PDF importer builds `StrokeStyle`, unless batch 4 lands before it is mounted.

Absent optional fields keep today's canonical bytes.
