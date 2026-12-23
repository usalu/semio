# Raster content phase 3: state and browser checks (2026-12-23)

Detail notes: `notes-formats-import-`, `notes-formats-export-`, `notes-content-render-`, `notes-content-integration-`, `notes-content-wgpu-`, `notes-shortcuts-swatches-phase3-2026-12-23.md`. Layer multi-selection, group, ungroup, merge and drag reorder predate this phase (`notes-layer-panel-2026-12-22.md`).

## Build state

- Type-checked with all targets: `raster-content`, `raster-content-render`, BMP, TIFF, WebP decoders.
- Tests: `raster-content` 2/2 passed. `raster-content-render` 1 passed, 2 failed before the fix below; rerun with the fix was running at freeze time.
- Not compiled: text/shape wiring (model to editor, React and wgpu hosts), export encoders, shortcuts/swatches.
- TypeScript (all raster tests): 407 pass, 4 skip, 1 fail. The failure is `📏️image-storage` (`DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES` no longer matches its fixture); not from this work.
- Over the 4,000 active-line limit: `semio-framework-surface-paint` (4,295), `semio-renderer-wgpu-scene-state` (4,536); both were over before.

## Framework fix made here

`◻️2d/📝️text/🔤️font/🧵️shape`: the lookup planner now drops the RightToLeft flag on substitution lookups (OpenType ignores it there). Without it Libertinus Serif failed to shape ("contextual or filtered layout authority requires resolution").

## Gaps to fix in the next edit phase

1. Text weight: only 400 exists. No shipped font has a bold face, so a Bold choice needs synthetic emboldening of the outlines in `🖼️content-render` (stroke outline united with fill).
2. Polygon: a drag always makes a triangle. Needs a sides option for the drag and point rows (move, add, remove) in the inspector.
3. An existing shape's kind cannot be changed in the inspector.

## Known limits

- Flatten of a selected set is "Merge Selected Layers" (adjacent, visible, normal blend, unlocked). "Flatten" alone still replaces all layers.
- No WebP stdio artifact kind; animated GIF imports the first frame only.
- Export: BMP, TIFF, WebP are uncompressed and refused above about 6.2 megapixels.
- Desktop typing uses the shell Sans font for the draft.
- Layered PSD import was not started.

## Browser checks (React, then wgpu), in English and German

1. Text: `t`, click, type including an IME composition; `mod+Enter` commits, `Escape` cancels, blur commits. While typing, `b e t u x d o [ ]` and Space type characters and switch nothing.
2. Text properties: family, size, italic (Libertinus Serif only), alignment, colour, line height; reopen the text on canvas; undo and redo each.
3. Turn into pixels, then paint on it; painting before that shows the refusal notice.
4. Shapes: `u`, pick each kind, drag; edit fill, stroke, width, radius; undo.
5. Layers: multi-select, group, ungroup, merge, drag onto a group, F2/inline rename, undo each.
6. Import: PNG, JPEG (rotated EXIF), GIF, BMP, TIFF, WebP (lossy, lossless, alpha); animated WebP and CMYK TIFF show a clear message. Paste an image from the system clipboard.
7. Export: PNG, JPEG, BMP, TIFF, GIF, WebP from the menu; open each file; progress and cancel; too-large refusal.
8. Keys: `o`, `shift+[`/`]`, `d`, `x`, `mod+=`/`-`, `shift+0`, `mod+0`, hold Space to pan, `shift+t` free transform. Check none collides with the browser or shell.
9. Swatches: foreground, background, swap, default, recent colours after painting and filling.
10. A new text or shape layer survives reload and appears on a second client.

# Bold text, polygon sides, shape kind (agent raster-content)

No Rust was compiled. Bun tests ran and pass (content-render, content commands, host content/stroke/gradient tools, raster config).

Build first: content, content-render, editor-content, editor-content-work, editor session config, paint2d scene, surface paint, engine wgpu, raster editor. Then run the content, content-render, editor-content, mode `tool-options` and wire-and-action-bridge tests.

Check in the browser (English and German):
1. Select a text layer: inspector row Weight / Schriftstärke, Regular/Bold, Normal/Fett. Bold is heavier and wider, letters do not collide, counters (o, e, b) stay open, edges look no darker than regular. Try Anta, Libertinus Serif (CFF outlines, the other winding) and Libertinus italic. Undo restores regular.
2. Shape tool with Polygon: the slider Sides / Seiten (disabled for other shapes) goes 3 to 64; the drag preview shows the same polygon that is added.
3. Select a polygon layer: inspector Sides / Seiten accepts 3 to 64; 2 or 65 is refused; the layer keeps its place. Undo restores it.
4. Select any shape layer: inspector Shape / Form changes rectangle, rounded rectangle, ellipse, line, polygon in place. A line gets a stroke in the fill colour; a flat line becomes a square around it. Undo restores the previous kind.
5. A layer of the old config without `shapeSides` is refused by the strict decoder; if the raster session config does not load, reset it.

Open: the on-canvas text field shows bold text in regular weight (`TextOverlayStyle` has no weight).

## Fault notice texts for the second wave (apply when mounting)

`X/🧬️schema/📢️fault-notices/🦀️.rs`, rows for `raster_refusal_fault_notices()`, next to the other `raster.merge.*` rows:

```rust
            ("raster.merge-clipping-split", LocalizedLabel::native("A clipping stack can only be merged whole. Also select the other layers of the stack.", "Eine Schnittmaskengruppe lässt sich nur vollständig vereinen. Auch die übrigen Ebenen der Gruppe auswählen.")),
```

Layer styles (`raster.style.value`, `raster.style.member`, `raster.style.no-silhouette`, `raster.style.render-failed`): use the four rows in `notes-wave2-layer-styles-2026-12-23.md`.

`X/🧪️tests/🧫️fixtures/📢️fault-notices/🔣️.json`, add to `notFault` (UI ids, not refusals), keeping the list's order:

```json
"raster-inspector.style",
"raster-shape-sides",
```

`raster-shape-sides` is already in the tree (first wave) and fails the coverage test now; the other identifiers count once their files exist, which they already do on disk, so both fixture entries can go in at the next edit phase.

Not this session's, still unclassified: `raster.outline.*` and `raster.stroke-*-requires-retained-work` (`🎮️commands/🖊️stroke`), `raster.paint.alpha-locked` (`🧽️magic-erase`), `raster.tiles.*` and `raster-image-tiles-require-retained-work` (image tiles).
