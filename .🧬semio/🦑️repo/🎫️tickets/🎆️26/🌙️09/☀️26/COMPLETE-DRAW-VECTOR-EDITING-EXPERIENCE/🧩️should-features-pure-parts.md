# 🧩️ Pure parts of the next "should" features

## ❌ Failures and gaps first

- **Nothing here has been run.** The modules are not mounted: no crate or package imports them yet.
- **No feature is usable yet.** Each needs the edits below, after the tree compiles.
- Outline view has no pure part worth a module.
- Export **presets** need a persisted field; only several scales in one step is covered.

## ✅️ Written (under `S/🧬️schema/🧮️geometry/`, Rust and TypeScript, shared fixtures, a third-party oracle in the TS test)

| Module | Oracle | Edits that connect it |
|---|---|---|
| `🎯️similarity` | lodash | mount; `E/🎮️commands/🎛️edit-selection`: operations `selectSameFill/Stroke/StrokeWidth/Type` mapping layers to `Item` (unlocked visible leaves) and emitting a selection effect; manifest options and schema; inspector actions (Rust, TS, schema); context menu; EN/DE labels |
| `🗜️export-scales` | lodash | mount; `E/🎮️commands/📤️export-document`: text argument `scales`, one file per scale with `scaled_file_name`, progress per scale, refusal notices EN/DE; inspector field |
| `📏️measure` | Three.js | mount; canvas-pointer-down: while Alt is held over another layer with a selection, publish `box_distances`; canvas window render: lines and labels as overlay records; units from the grid |
| `🎨️swatch-extraction` | lodash | mount; one command on the existing document-swatch mutation; button in the swatch section; context menu |
| `⚓️anchor-alignment` | lodash | mount; `PathEdit` gets `align {axes, target}` over the selected anchors (handles move with them), Rust, TS, schema, inspector node section |
| `✂️divide` | polygon-clipping | mount; implement `Regions` over `RegionRequest::Resolve` in the region job (one `divide_step` per turn); new `editSelection` operations `divide` and `trim`; new layers take the style of their topmost member |
| `🔲️pixel-grid` | lodash | mount; window options `pixel grid` and `pixel preview` (window config); canvas render: grid lines, raster through the existing raster plan |
| `🧩️face-picking` | d3-polygon | mount; new utility: faces from `✂️divide`, drag picks faces, union them (Alt removes), one edit at release |

## 🧾️ Without a module

- **Outline view:** a window option; the canvas render replaces every paint by a hairline and no fill.
- **JPEG export:** the repository has its own encoder, `s.stdio` `📸️jpg/…/🚪️io/✍️encoder` (`encode_jpg`); no new dependency. Connect: a `jpg` arm beside `png` in `📤️export-document/🧵️export`, on white, with a quality argument.

## 🗄️ Features that need persisted fields (after the artboards rewrite)

| Feature | Model |
|---|---|
| Live corners (44) | per-anchor `cornerRadius` on path segments; geometry derives the rounded outline |
| Blends | layer node `blend {from, to, steps}`; steps derived, never stored |
| Shared styles and global colours (77) | document `styles[] {id,name,fill,stroke,effects}`, layers reference `styleId` |
| Export presets | document `exportPresets[] {id,name,format,scales,background}` |
| Variable-width stroke (59) | `StrokeStyle.widthProfile: [{at, left, right}]` |
| Gradient mesh (66) | fill kind `mesh {rows, columns, points[], colors[]}` |
| Named swatch libraries (70) | document `swatchGroups[] {id,name,swatches[]}` |
| Layer colour labels (105) | `DrawingLayerBase.label: Option<colour id>` |
| Symbol overrides (114) | instance `overrides[] {layerPath, property, value}` |
| Comments (183) | own event kind on the document: `comment {id, anchor, author, text, resolved}` |

## 📝️ Handover notes

- Each module has its own plain input types on purpose (no schema types), so the connecting code maps layers into them.
- Rust: mount each `🦀️.rs` in `S/🧬️schema/🧮️geometry/🦀️.rs`; its test module is already declared and reads its fixture with `include_str!`, using `serde_json`.
- TypeScript tests are `bun:test`; no result for them was reported back to the author.
- `🎯️similarity`: paints compare colours within half an 8-bit step, gradients by kind and stops only (not position); a pattern compares by a key the caller supplies.
- `✂️divide`: the last member of a face is the topmost shape (its style wins); the face capacity is 256 and `divide_step` returns nothing above it.
- `🗜️export-scales`: at most 8 scales, each above 0 and at most 16.
- "Tree compiles" was still outstanding when this was written: no existing draw, wgpu or shared-contract Rust file was to be edited before it.
