# Second wave: thumbnails, history panel, image drop (2026-12-23)

Written during a build round. No existing file was edited; nothing new is mounted. No Rust was compiled.
`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `UI` = `🧰️framework/🔨️modules/🖱️ui`, `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`.

## Blocker found (not ours, reported as `g1-m18-707`)
`R/🧱️elements/🛠️ShellHelpers/🖼️media-clipboard/🟦️.ts` imports `./🧭️route/🟦️.ts`, which is not on this machine and not in git. `file-drop-port`, `input-funnel`, `document-transfer-ref` and `surface-point` reach it, so the React shell cannot bundle until its owner saves it. Not recreated (brief).

## 1. Layer thumbnails

Found: a tree row takes `icon: UiText` (512 bytes). React already draws a `data:image/…` icon as an `<img>`; wgpu maps the icon to `IconName` and falls back to `CircleDot`. A `Component::Image` child is supported by both hosts but paints as a 6-line block under an open row, not a thumbnail. No plugin shows tree thumbnails today.

New (`UI/🖼️row-thumbnail/`): a std-only crate `semio-framework-ui-row-thumbnail` plus TS twin. 16×16, 16-colour indexed PNG data URL (at most 422 bytes), at most 16 samples per cell (so bounded work for any image size), `Cache::resolve(key, budget, make)` (LRU; a row beyond the budget keeps its icon until the next render), `decode` for wgpu. Layer pixels only: mask, opacity and transform are not applied; groups, adjustments and text or shape layers keep their icons.

The key is the asset child id (a content hash), so undo and redo hit the cache. The layers panel is already in the dirty scope after painting (`🖥️app/🦀️.rs:170`).

### Edits (apply A, B and C together: A without C loses the pixel-row icon in wgpu)
A. Root `Cargo.toml`: add `"🧰️framework/🔨️modules/🖱️ui/🖼️row-thumbnail/📦️packages/🦀️rust",` to `members`, and to `[workspace.dependencies]`:
```toml
semio-framework-ui-row-thumbnail = { path = "🧰️framework/🔨️modules/🖱️ui/🖼️row-thumbnail/📦️packages/🦀️rust" }
```
Register the crate as other crates are (`📋️build-owners.json`, project file), then update the lock.

B. `X/✏️editor/📌️panels/📦️packages/🦀️rust/Cargo.toml`: `semio-framework-ui-row-thumbnail = { workspace = true }`.
`X/✏️editor/📌️panels/🗿️artifact/🦀️.rs`, imports and helper:
```rust
use semio_framework_ui_row_thumbnail as thumbnail;
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

const THUMBNAILS_PER_RENDER: usize = 32;

thread_local! {
    static THUMBNAILS: std::cell::RefCell<thumbnail::Cache> = const { std::cell::RefCell::new(thumbnail::Cache::new(256)) };
}

/// 🖼️ The cached picture of a pixel layer's own pixels, made while this render's budget lasts.
fn layer_thumbnail(layer: &RasterLayerNode, document: &RasterDocument, budget: &std::cell::Cell<usize>) -> Option<String> {
    let RasterLayerNode::Pixel { image_key: Some(key), .. } = layer else { return None };
    let asset = document.assets.get(key)?;
    let image = asset.local_owner::<SemioImageSnapshot>()?;
    let frame = image.frames.first()?;
    let mut left = budget.get();
    let url = THUMBNAILS.with_borrow_mut(|cache| cache.resolve(&asset.child_id, &mut left, || thumbnail::render(&frame.rgba8, image.width as usize, image.height as usize)));
    budget.set(left);
    url
}
```
**Version for the asset accessor (use this one once `step-d-asset-accessor-2.patch` is applied; see `notes-asset-accessor-2026-12-23.md`).** The block above reads the pixels directly and fails the asset-door law. Replace its two `use` lines and `layer_thumbnail` with the following; the constants and `thread_local!` stay.
```rust
use semio_framework_ui_row_thumbnail as thumbnail;
use semio_s_artifact_raster_raster_model::{asset_extent, asset_pixels, InlineAssets};

/// 🖼️ The cached picture of a pixel layer's own pixels, made while this render's budget lasts.
fn layer_thumbnail(layer: &RasterLayerNode, document: &RasterDocument, budget: &std::cell::Cell<usize>) -> Option<String> {
    let RasterLayerNode::Pixel { image_key: Some(key), .. } = layer else { return None };
    let asset = document.assets.get(key)?;
    let (width, height) = asset_extent(asset).ok()?;
    let pixels = asset_pixels(asset, &InlineAssets).ok()?;
    let mut left = budget.get();
    let url = THUMBNAILS.with_borrow_mut(|cache| cache.resolve(&asset.child_id, &mut left, || thumbnail::render(&pixels, width as usize, height as usize)));
    budget.set(left);
    url
}
```
An image without a frame gives empty pixels, for which `thumbnail::render` returns `None` (`sample` rejects a length mismatch). A pending image keeps the row icon.

Thread `budget: &std::cell::Cell<usize>` through `layer_tree_item` and `layers_row` (created in `render` as `let budget = std::cell::Cell::new(THUMBNAILS_PER_RENDER);`), and in `layer_tree_item` replace `.icon(row_text(icon_id, …)?)` with:
```rust
        .icon(row_text(layer_thumbnail(layer, document, budget).as_deref().unwrap_or(icon_id), "raster layer icon admission failed")?)
```
Check: the existing panel unit test may expect `"image"` as the pixel row icon.

C. wgpu.
- `UI/📜️declaration/🧩️ui-graph/🌲️field-section-and-tree-nodes/🦀️.rs`, `UiTreeItemNode`, after `icon_id`:
```rust
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
```
  Every literal of the struct (about 59, mostly the wgpu shell's `🐚️Shell/…/📥️staging` panel builders and `🔍️inspector-helpers`) gets `thumbnail: None,`; `cargo check` names each. Keep the TS and schema leaves of `UiTreeItemNode` in step.
- `UI/🌳️retained/🌳️tree/🔀️reconcile/🌲️tree-item-nodes/🦀️.rs`, in `tree_item` before the literal, and the two fields:
```rust
    let thumbnail = props.icon.as_ref().map(|icon| icon.as_str()).filter(|icon| icon.starts_with("data:image/png;base64,")).map(str::to_owned);
        icon_id: if thumbnail.is_some() { None } else { props.icon.as_ref().map(icon_name) },
        thumbnail,
```
- `UI/🎯️targets/🧊️wgpu/🖌️paint/🌲️retained-tree-node-painting/🦀️.rs`, after the `push_icon` block near line 215:
```rust
                if let Some(cells) = item.thumbnail.as_deref().and_then(semio_framework_ui_row_thumbnail::decode) {
                    let x = if inline.is_rtl() { bounds.x + bounds.w - (indent - bounds.x) - TREE_ICON_SIZE } else { indent };
                    let y = row.y + (row.h - TREE_ICON_SIZE) * 0.5;
                    let pixel = TREE_ICON_SIZE / semio_framework_ui_row_thumbnail::SIDE as f32;
                    for (line, run) in cells.chunks(semio_framework_ui_row_thumbnail::SIDE).enumerate() {
                        let mut column = 0;
                        for same in run.chunk_by(|a, b| a == b) {
                            let [r, g, b, a] = same[0];
                            if a > 0 {
                                draw.push_solid([x + column as f32 * pixel, y + line as f32 * pixel, same.len() as f32 * pixel, pixel], Rgba::from_srgb8(r, g, b, a));
                            }
                            column += same.len();
                        }
                    }
                }
```
  and the label offset near line 235: `if item.icon_id.is_some() || item.thumbnail.is_some()`. Same in `🖌️paint/🔬️reference/🦀️.rs` (581–584). Add the dependency to the manifest owning `🎯️targets/🧊️wgpu` paint. Unverified: whether up to 256 quads per row fit the per-step retained output claim.

D. Optional, React, `R/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx` (~line 231): `resolveControlIconNode(props.icon, props.icon.startsWith("data:image/") ? 16 : 12)`.

## 2. History panel
Already present: `try-build-definition` appends `framework.panel.history` (body `framework.body.history`, "History"/"Verlauf", Settings group) to every app and the framework renders it; row labels come from command and mutation labels. Raster needs no code. Undo and redo are the framework's.

New: `X/✏️editor/🧪️tests/🔬️unit/⏪️history-panel/` (`fixture.json`, `history-panel.test.ts`, `🦀️.rs`). The fixture lists the literally registered mutating commands (not those registered through the table loops). The TS test is a source check with no third-party oracle. Not verified in a browser: that the tab is reachable in both hosts' default layout.

Mount: `X/✏️editor/🧪️tests/🥣️layer/🧪️.rs`:
```rust
#[path = "../🔬️unit/⏪️history-panel/🦀️.rs"]
mod history_panel;
#[path = "../🔬️unit/🛬️file-drop/🦀️.rs"]
mod file_drop;
```

## 3. Image drop onto the canvas
Found: `importPngFile` declares only `media_clipboard`. The Paint2d surface has no `data-drawing-surface`, so React drops skip the clipboard placement and, without a file drop port, open the image as a new document. wgpu (browser and native) asks `AppDefinition::file_drop_port` and also falls back to Open File. `command_args` replaces the list, so both ports must be passed together.

`DROPPED_FILE` (`droppedFile`) is consumed by React's `input-funnel`: it checks the port's action and turns the file into the picker's `requestFileOpen`, so raster never receives the argument. wgpu reads the file itself and sends the usual payload. Undo is the existing `importPngFile` path (`raster_file_picker_imports_png_as_one_undoable_layer`).

### Edit, `X/✏️editor/🔌️app-assembly/🦀️.rs` line 144
```rust
            .command_args("importPngFile", [
                ActionArgDef::media_clipboard(&["image/png", "image/jpeg", "image/gif", "image/bmp", "image/tiff", "image/webp"], crate::commands::import_png::MAX_FILE_BYTES),
                ActionArgDef::file_drop(&["image/png", "image/jpeg", "image/gif", "image/bmp", "image/tiff", "image/webp", ".png", ".jpg", ".jpeg", ".gif", ".bmp", ".tif", ".tiff", ".webp"], crate::commands::import_png::MAX_FILE_BYTES),
            ].concat())
```
New: `X/✏️editor/🎮️commands/📥️import-png/🧪️tests/drop.json`, `drop.test.ts`, `X/✏️editor/🧪️tests/🔬️unit/🛬️file-drop/🦀️.rs`.
`drop.test.ts` stands in for the media clipboard module because of the blocker; drop the `mock.module` once the route file exists.

### Framework findings (existing files, for their owner)
- `R/🎯️targets/🧊️wgpu/🌐️browser-host/🟦️.ts` line 336 sends `x`, `y`, but the contract and `HostDroppedFile` read `at`, so the drop point is lost and the active window is used. Fix:
```ts
        noteFileDrop(files.map((file) => ({ ...pickedFiles.hold(file), at: [client.x - box.left, client.y - box.top] as const })));
```
- `R/🧱️elements/🐚️Shell/🧪️tests/🚪️wgpu-host-door-remainder/🦀️.rs` `neither_renderer_accepts_an_os_file_drop` is stale: both hosts accept OS drops.

## Tests run (Bun, each file alone)
| File | Result |
| --- | --- |
| `UI/🖼️row-thumbnail/🧪️tests/🟦️.ts` (sharp) | 11 pass, 0 fail |
| `X/✏️editor/🎮️commands/📥️import-png/🧪️tests/drop.test.ts` (sharp) | 4 pass, 0 fail (clipboard module stood in) |
| `X/✏️editor/🧪️tests/🔬️unit/⏪️history-panel/history-panel.test.ts` | 36 pass, 0 fail |

## Coordinator, after mounting
Compile and test `semio-framework-ui-row-thumbnail`, the raster workspace (layer test crate, panels, app assembly), the wgpu UI crates. In a browser, both hosts, English and German: thumbnails after paint, undo, redo; history tab; drop PNG and JPEG on the canvas, then undo; drop a `.semio` file (still opens); keyboard route for adding an image stays Import Image.
