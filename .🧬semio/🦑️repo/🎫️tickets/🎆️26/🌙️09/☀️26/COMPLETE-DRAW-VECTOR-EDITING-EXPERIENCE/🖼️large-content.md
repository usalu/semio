# Large content: draw on the raster worker's image mechanism

2026-12-22, read at 20:50 while that code was still being written. Line numbers drift; re-read before editing. Nothing compiled or run.
**Decision:** draw uses the framework image references and tile trees. We build no second image store. Proof of today's limits: `🖼️large-content-proof.md`.

`F` = `🧰️framework/🔨️modules`, `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `P` = `F/🔲️pixels`, `W` = `M/🏪️store/👷️worker`,
`S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `ST` = `S/../🧱️structure/🧬️schema/🧬️mutations`,
`R` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END`.

## Failures

1. **No image can reach a peer yet.** Blob frames exist only in Rust (`F/📡️replication/📡️wire/🫧️blob/🦀️.rs`); no hub handler calls the blob service (`🌎️hub/🗿️artifact-authority/🧱️chunk-cas/🫧️tile-blob/🦀️.rs:136`), no actor or worker uploads or fetches, no TypeScript frame codec was found. Swapping draw's schema before that would break shared pictures.
2. **Fonts cannot be named** by their reference line (see Fonts).
3. **Originals are not kept** by their design: only decoded RGBA8 tiles. Draw needs the file for JPEG pass-through (see Exports).
4. **No scaled levels** exist in their mechanism.
5. **References come from forward operations only** (`F/📡️replication/🔗️causal/🦀️.rs:852`): pictures that are only in a snapshot (SVG import, opened file) are named by no envelope.
6. **The large-edit refusal is inert:** no mutation enum declares `sync_bounded`; draw faults as `member.publication`.
7. **Draw imports only small pictures today:** 16,777,216 pixels (`S/✏️editor/🎮️commands/📥️import-image/🦀️.rs:12`), and draw declares no `import_maximum_bytes`, so the staged file route stops at 4 MiB of base64 (`R/notes-large-imports-2026-12-22.md`).
8. A paste of many layers leaves the hub outbox in batches of 16 envelopes, so peers can see half of it.

What we need from them (failures 2 to 5 and more) is written to them in `R/note-from-draw-large-content-2026-12-22.md`.

## Mechanism and what draw connects

| Part | Their mechanism: exists | Still missing (file:line) | Draw connects |
|---|---|---|---|
| Reference | `ImageReference{root,width,height}` (`F/📡️replication/🎮️mutation/🖼️image-reference/{🦀️.rs,🟦️.ts}`), `Mutation::references` (`F/📡️replication/🎮️mutation/🦀️.rs:64`), envelope line (`F/📡️replication/🔗️causal/🦀️.rs:74,852`) | `MutationKind::references` landed at 20:51 (`M/📡️spr/🎮️command/🦀️.rs:279`); no leaf declares it yet, raster included | `DrawingImageAsset{width,height,samples}` becomes `{width,height,root}`: `S/🧬️schema/{🦀️.rs:447,🟦️.ts,🔣️.json,🛰️.proto,🔗️.graphql}`, `📸️snapshot/*`, `🔺️diff/*`, `✅️validation` (`🦀️.rs:118`), `🧬️mutations/{🦀️.rs:28,🟦️.ts}`, `ST/📥️import-image-asset` (declares `references`), `🔨️modules/🏠️host/🧰️owned` (digest, footprint, arena, candidate, retirement), sqlite (`S/🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql:5` drops `draw_asset_sample`), all fixtures |
| Tile tree | `P/🧱️tiles`: `EncodeJob`, `TileWriter`, `ReadJob`, `blob_links` (`🔗️links/🦀️.rs:39`); 128 px tiles, 64 KiB blobs, side 16,384, 67,108,864 px | a row-fed ingest: `EncodeJob::step` wants the whole picture | replace `drawing_image_samples` (`S/🧬️schema/🦀️.rs:220`) by one region/level read port that can answer "pending" |
| Local stores | browser `W/🧱️blob-cache/🗄️store/🟦️.ts`; folder crate `F/📁️filesystem/🫙️blob-folder` | outbox pins no blob yet; folder save does not write them (`R/notes-tile-format-2026-12-22.md`) | import puts blobs before the edit names them |
| Transfer and hub | Rust frames, hub service over five backends, quota 4 GiB per space, code `sync.blob-missing` | failure 1; hub checking of references | nothing of ours; a two-user test |
| Undo history | inverse carries the small asset; nothing deletes blobs in their version 1 | later cleanup must mark references in inverses and snapshots | nothing beyond the schema; test delete, undo, reload |
| Placeholder | design section 9 (raster wording) | arrival and missing-blob events, progress, cancel | rectangle at picture size in canvas and viewer, label EN and DE, also for screen readers |
| Scene raster, mounted canvas | `CompositeJob::new_banded` | tile display (their S8c) | `S/🧬️schema/🎬️scene/{📋️prepare,📷️raster (🦀️.rs:58,87,147),🧵️mounted/*,🖼️asset,🔑️keys,🗺️plan-model,🎀️decoration}`; the PNG data URI path goes away |
| Viewer | none | none of its own | `S/👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/{🦀️.rs,📤️json}`: same scene entry `(root, level)` and placeholder as the editor |
| Pixel readers | `ReadJob` | levels | trace (`S/🧬️schema/🎬️scene/🔍️trace/🦀️.rs:78-89`), paint sampling, `🧮️geometry/〰️fitting`, `🧵️vector`, `📝️text/🖊️dash` |
| Crop | none needed: size and layer crop stay | nothing | `S/🧬️schema/🖼️image/✂️crop` unchanged; sampling reads only tiles under the crop |
| Scaled levels | none | all of it (ask) | level by device pixels per source pixel; `clamp(floor(log2(1/d)),0,last)`; never a whole 64 Mpx buffer |
| Import PNG, JPEG | streaming decoders are their S8a, not written | row-fed ingest, EXIF orientation | `S/✏️editor/🎮️commands/📥️import-image/*` (limits `🦀️.rs:11-12`, `import_maximum_bytes`), `S/🚪️io/🖼️image/*` (retire `🧬️blob`), SVG import (`S/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/…/📄️document`) |
| Import WebP | none for lossy | browser decodes and tiles; native refuses with an EN/DE text | the tiles are the rendition: no stored PNG copy |
| Export PNG | `PngRowEncoder` (`P/📷️png/✍️encode/🧵️rows`), banded compositor | source tiles in the compositor (their S8b) | `S/✏️editor/🎮️commands/📤️export-document` (`🟦️.ts:15`), scene raster |
| Export SVG | row encoder | original bytes | `S/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/…/🧵️write/{🦀️.rs:185,🟦️.ts:100}`: original if upright, else PNG by rows |
| Export PDF | none | original bytes | `…/📖️pdf/…/🧵️write/🦀️.rs:134,426`: JPEG original as `DCTDecode`, else rows of level `k` |
| Clipboard | none | copy of a tree across spaces | `S/✏️editor/📋️clipboard/{🦀️.rs:78-107,🟦️.ts,🧵️job (🦀️.rs:364-407),🛫️encode:57,🛬️decode:96-99,🖼️assets,🧬️schema}` carry `{width,height,root}`; system clipboard PNG is built from tiles |

Exports wait for missing blobs and refuse with a count when they cannot be had; never a silent placeholder. Every job has progress and cancel.

## Fonts

**No, their line cannot carry a font today.**
- Storing and moving the bytes would work: `BlobPut` (`F/📡️replication/📡️wire/🫧️blob/🦀️.rs`) and the hub service (`…/🫧️tile-blob/🦀️.rs:136-165`) accept any bytes up to 65,536 under their BLAKE3.
- Naming them does not: a reference is only `<64 hex>:<width>x<height>` (`🖼️image-reference/🦀️.rs:10-14,47-58`), and the walk from a root accepts only image root, node and tile blobs (`P/🧱️tiles/🔗️links/🦀️.rs:39`). No peer or hub could follow a font.
- Rejected: packing font bytes into fake pixels. It loses the length, shows as a picture to every consumer, and is a patch.

So `F/📦️content` **stays, unmounted, and is not to be mounted as a second transport** (its 262,144-byte chunks do not even fit a blob, and nothing carries its `ContentReference` either). We ask for one more entry kind in their line, a byte file `{root, byteSize}` over blobs of at most 64 KiB; it serves fonts and originals. When it lands: fonts and originals use it, `📏️probe` (header sizing and limits, both languages) moves to `P`, and `📦️content` is removed. `🔤️fonts-plan.md` waits for this.

## Ours: large edits without images

- **A0, any time, safe alone:** on `DrawingMutation` (`S/🧬️schema/🧬️mutations/🦀️.rs:27`) add `sync_bounded(CreateLayer, UpdatePathGeometry, UpdateText, ReplaceTextPath, DragLayers, RotateLayers, ScaleLayers, DragPathPoints)`. A too-large gesture is then refused with `sync.edit-too-large` (`M/🏪️store/🎮️one-item/🦀️.rs:69-76`).
- **A1, large paste as one atomic group** (details `🧾️hub-atomic-groups.md`): a `grouped` marker on `TransactionRef` instead of the `#original-media` tool test; atomic maximum from 2 to 8 MiB (`F/📡️replication/🚪️io/💾️binary/🔗️causal/🧩️atomic-group.rs:17` and TS twin); the producer writes `AtomicBackboneSender::edit_prefix` (today only the hub relay does, `…/🏪️atomic-hub.rs:127`); hub resend check, group deadline and byte bound; then delete `ATOMIC_SOCKET_PERSISTENCE_ENABLED` (`🌎️hub/🏗️bootstrap/🔌️document-socket/🦀️.rs:39,323,787`). Worker retention must cover 8 MiB. Test: 1,000 layers, second user sees all or nothing, one undo.
- A single row above 262,144 bytes (one huge path) is not solved by groups. Their planned spill (design S9, `CausalPayload` inline or blob) is the fix; do not build ours.

## Order after "tree compiles"

1. A0.
2. Put every pixel reader behind the one asset port (pending-aware), representation unchanged. Needs nothing from them.
3. Tell them the requirements; agree the byte reference, levels and row-fed ingest.
4. **Gate:** failure 1 fixed. Then in one change: schema swap, `references`, import into tiles, local stores, fixtures, sqlite, clipboard packet, SVG import.
5. Canvas and viewer on `(root, level)` with placeholder.
6. Exports, then system clipboard.
7. A1.
8. Originals and fonts on the byte reference; remove `📦️content`.

## Tests (language-agnostic JSON, TypeScript and Rust, third-party oracle)

Pixels and roots equal `sharp` plus `@noble/hashes` for orientations 1 to 8; limits at 67,108,864 and one column more, side 16,384/16,385; two users: import, peer placeholder then picture, delete and undo, author offline after publishing; export on an empty device after archive round trip; cropped and turned picture above 16,777,216 pixels exported to PNG, SVG, PDF.

## Image media type: prepared Rust edit (apply only after the draw libraries are reported clean)

`S` = draw `✳️any`, `I` = `S/✏️editor/🎮️commands/📥️import-image`. The TypeScript side is applied (host labels a bounded file with its own type; a pasted
or dropped file is no longer replaced by a file picker; detection by content). Shared fixture: `I/🧪️tests/🧫️fixtures/🔎️content/🔣️.json`.

1. `I/🦀️.rs`: replace the whole `source_mime` line by

```rust
const IMAGE_SIGNATURES:[(&str,&[u8]);2]=[("image/png",b"\x89PNG\r\n\x1a\n"),("image/jpeg",b"\xff\xd8\xff")];
/// 🔎️ The one image detection of both import routes: the first bytes of the file decide, never the type a host declared.
pub fn image_content_mime(prefix:&[u8])->Option<&'static str>{IMAGE_SIGNATURES.iter().find(|(_,signature)|prefix.starts_with(signature)).map(|(mime,_)|*mime)}
fn data_url_body(payload:&str)->Option<&str>{let rest=payload.strip_prefix("data:")?;let comma=rest.bytes().take(520).position(|byte|byte==b',')?;rest[..comma].ends_with(";base64").then(||&rest[comma+1..])}
fn base64_head(body:&str)->Option<[u8;9]>{
 let mut head=[0;9];
 for(group,bytes)in body.as_bytes().get(..12)?.chunks_exact(4).zip(head.chunks_exact_mut(3)){
  let mut word=0u32;
  for &digit in group{word=word<<6|u32::from(match digit{b'A'..=b'Z'=>digit-b'A',b'a'..=b'z'=>digit-b'a'+26,b'0'..=b'9'=>digit-b'0'+52,b'+'=>62,b'/'=>63,_=>return None});}
  bytes.copy_from_slice(&word.to_be_bytes()[1..]);
 }
 Some(head)
}
pub fn source_mime(input:&ImportImage)->Option<&'static str>{image_content_mime(&base64_head(data_url_body(&input.payload)?)?)}
/// 🧾️ The payload as a data URL carrying the media type of its content, which the decoder checks; `None` when it already does.
pub fn relabelled_source(input:&ImportImage)->Option<String>{
 let mime=source_mime(input)?;
 if input.payload.strip_prefix("data:").and_then(|rest|rest.strip_prefix(mime)).is_some_and(|rest|rest.starts_with(";base64,")){return None;}
 Some(format!("data:{mime};base64,{}",data_url_body(&input.payload)?))
}
```

2. `I/🧵️admission/🦀️.rs`: add `source:Option<String>` to `Workspace` (and `source:None` at its one constructor, line ~63). Where the job is
   created set `owner.original_mut().unwrap().source=import_image::relabelled_source(payload);` first and pass
   `data:workspace.source.as_deref().unwrap_or(payload.payload.as_str())`; pass the same expression to `job.advance(…)`.
3. `I/🎟️reserved-image.rs`: delete `picker_raster_format`'s media-type conditions, so it reads
   `match import_image::image_content_mime(prefix){Some("image/png")=>Some(PickerRasterFormat::Png),Some(_)=>Some(PickerRasterFormat::Jpeg),None=>None}`,
   drop the `media_type` parameter and the `match media_type{…"selected image media type is unsupported"…}` block (lines ~92-99).
4. Rust test in `I/🧪️tests/🔬️unit/🦀️.rs`: for every fixture row, `source_mime` of `{payload}` equals `mime`, and `image_content_mime` of the decoded
   body equals it for the data-URL rows (the reserved route). A test there that expects a refusal for a mismatched declared type changes to acceptance.

The native wgpu picker labels `data:application/<first extension>` (`…/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs:278`); content detection
makes that harmless, so it needs no change for draw.

## wgpu: paste and drop an image into a drawing (prepared Rust edit, NOT applied, never compiled)

Apply after the draw libraries are reported clean. `R` = `M/📺️renderer/🧑‍🎨engine`, `E` = `R/🧱️elements`, `T` = `R/🎯️targets/🧊️wgpu`, `ST` below = `E/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging`.

### Today (read from source)

| Path | Trace | Result |
|---|---|---|
| Native drop | `T/🪟️winit-app/🚀️native-winit-app/🦀️.rs:536` → `note_host_file_drop` (`ST/🪝️window-actions/🖱️pointer-input/🦀️.rs:77`) → `ST/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs:168` → `OPEN_ARTIFACT_FILE` → `ST/🔀️actions/🎬️shell-actions/🎯️dispatch-action/📂️open.rs:7` | image refused `open-file.no-native-codec` (extension check) |
| Browser drop | `T/🌐️browser-host/🟦️.ts` `installNaturalFileDropV1` → `noteHostFileDrop` → `🎞️frame-worker/📨️receive/🟦️.ts:84` → `semioWgpuHostFileDrop` (`T/🧊️renderer/🦀️.rs:196`) → deferred-menus `:183` → `…/🌐️open.rs:7` | opens as a file, never inserted |
| Browser paste | `🌐️browser-host/🟦️.ts:212` → `paste-image-data-url` → `T/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs:825` → ink editor stream only | image does nothing on a drawing; the key chord separately pastes the retained fragment (`ST/📄️docs/🧬️component/🦀️.rs:71`), external text and SVG never reach it |
| Native paste | `ST/🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs:125-155` → `WorkspacePasteRequest` → `NativeClipboardJob` (`🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🏃️host`) | text only |

**Native clipboard images: nothing today.** All three readers ask for text (`📋️native-read/🍎️child.rs:120` `NSPasteboardTypeString`, `🪟️windows-read` `CF_UNICODETEXT`, `🐧️linux-read` `UTF8_STRING`). `ClipboardContent::ImageRgba8` has no producer. `arboard` (already a dependency) is used for writing only; its `get_image` is unbounded and blocking. Without a new dependency the three readers can be extended to PNG (`NSPasteboardTypePNG`, registered format `"PNG"`, target `image/png`) into the same bounded pipe; that is not written here. Until then native `Cmd/Ctrl+V` cannot paste an image.

**Native drop point: not available.** winit 0.30 `DroppedFile` has no position and sends no `CursorMoved` during an OS drag, so a native drop lands at the view centre of the active window. The browser has the point (`x`,`y` on each dropped row, applied in TS).

**Undo steps (same as React):** SVG files, and PNG files up to 1 MiB when more than one file arrives, share one `paste` with `dslTexts`. JPEG, GIF, WebP, PDF and larger PNG are one import each, so one undo step each. One step for all needs an import command that takes several files.

### Already in the tree

`E/🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🦀️.rs` and `E/🏛️ShellHost/🛬️natural-file-drop/🧩️placement/🦀️.rs` (twins with tests on the TS fixtures, unmounted). TS page sends all dropped files in one message with `x`,`y`.

### 1. Mount the twins: `ST/📂️doc-open/🧬️component/🦀️.rs`

```rust
#[path = "../../../../../../🛠️ShellHelpers/🖼️media-clipboard/🧭️route/🦀️.rs"]
pub mod media_route;
#[path = "../../../../../../🏛️ShellHost/🛬️natural-file-drop/🧩️placement/🦀️.rs"]
pub mod media_placement;
```

`Cargo.toml` of that crate: `semio-framework-io-base64` (already used by `open.rs`), `serde_json` under dev-dependencies.

### 2. New `ST/📂️doc-open/📥️media-intake/🦀️.rs` (mounted as `pub mod media_intake;`)

```rust
//! 📥️ Routes dropped and pasted files to a program's media ports and reads only what a port takes.
use super::media_route::{route_media_file, MediaFileRoute, MediaPort, MEDIA_SNIFF_BYTES};

/// 🔎️ The media ports an app declares, in priority order.
pub fn media_ports(app: &semio_framework::AppDefinition) -> Vec<MediaPort> {
    app.commands.iter().chain(app.modes.iter().flat_map(|mode| mode.commands.iter())).filter_map(|command| {
        let schema = |id: &str| command.args.iter().find(|arg| arg.id == id).map(|arg| &arg.schema);
        let semio_framework::ArgSchema::String { options, .. } = schema("clipboardMedia")? else { return None };
        let semio_framework::ArgSchema::Number { max: Some(max), .. } = schema("clipboardMediaBytes")? else { return None };
        let default = |id: &str| command.args.iter().find(|arg| arg.id == id).and_then(|arg| arg.default.as_ref());
        let paged = default("fileAccept").is_some() && default("fileMaximumBytes").is_some();
        let maximum_count = default("fileMaximumCount").and_then(semio_framework_value::DslValue::as_f64).filter(|count| paged && *count > 1.0).map(|count| count as u32);
        (!options.is_empty()).then(|| MediaPort { action: command.id.clone(), mime_types: options.iter().map(|option| option.value.clone()).collect(), maximum_bytes: *max as u64, maximum_count })
    }).collect()
}

/// 🗂️ One file the host holds: a native path or a page token.
pub enum MediaHandle {
    #[cfg(not(target_arch = "wasm32"))]
    Path(std::path::PathBuf),
    #[cfg(target_arch = "wasm32")]
    Picked(super::BrowserPickedFile),
}

pub struct RoutedMedia {
    pub placed: Vec<(usize, super::media_placement::DroppedSource)>,
    pub refused: Vec<(String, u32)>,
    pub unrouted: Vec<MediaHandle>,
}

fn png_size(bytes: &[u8]) -> [f64; 2] {
    let side = |at: usize| bytes.get(at..at + 4).map_or(0.0, |word| f64::from(u32::from_be_bytes(word.try_into().expect("four bytes"))));
    if bytes.starts_with(b"\x89PNG") { [side(16), side(20)] } else { [0.0, 0.0] }
}

/// 🚏️ Runs on the shell I/O lane; `head` and `whole` are the platform readers.
pub async fn route_media(ports: &[MediaPort], files: Vec<MediaHandle>) -> RoutedMedia {
    let mut routed = RoutedMedia { placed: Vec::new(), refused: Vec::new(), unrouted: Vec::new() };
    for file in files {
        let Ok((name, declared, size, head)) = head(&file, MEDIA_SNIFF_BYTES).await else { routed.unrouted.push(file); continue };
        match route_media_file(ports, &declared, size, &head) {
            MediaFileRoute::Unrouted { .. } => routed.unrouted.push(file),
            MediaFileRoute::TooLarge { port, .. } => routed.refused.push((name, ports[port].maximum_bytes as u32)),
            MediaFileRoute::Import { mime_type, port } => match whole(&file, size).await {
                Ok(bytes) => {
                    let size = png_size(&bytes);
                    routed.placed.push((port, super::media_placement::DroppedSource { name, mime_type, bytes, size }));
                }
                Err(()) => routed.unrouted.push(file),
            },
        }
    }
    routed
}

#[cfg(not(target_arch = "wasm32"))]
async fn head(file: &MediaHandle, limit: usize) -> Result<(String, String, u64, Vec<u8>), ()> {
    use std::io::Read;
    let MediaHandle::Path(path) = file;
    let open = std::fs::File::open(path).map_err(drop)?;
    let size = open.metadata().map_err(drop)?.len();
    let mut bytes = Vec::new();
    open.take(limit as u64).read_to_end(&mut bytes).map_err(drop)?;
    Ok((path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default(), String::new(), size, bytes))
}

#[cfg(not(target_arch = "wasm32"))]
async fn whole(file: &MediaHandle, size: u64) -> Result<Vec<u8>, ()> {
    let MediaHandle::Path(path) = file;
    super::read_picked_file(path, u32::try_from(size).ok()).map_err(drop)
}
```

wasm `head`/`whole`: loop `read_picked_range(token, start, end)` (`ST/📂️doc-open/🎨️theme-file-import-and-accessibility/🌐️open.rs:70`, make it `pub(crate)`) in 1 MiB ranges; `declared` = `mime`; release the token after `whole`. A PNG has its size at bytes 16..24; SVG needs none; JPEG/GIF/WebP import alone and are centred on the point, so their `size` only offsets files laid out beside each other (they overlap at the point until a size reader is shared here).

### 3. World point: `E/🗣️Interpreter/🎯️targets/🧊️wgpu/🧩️retained-ui-engine/📕️close-scene-pointer-and-dispatch/🦀️.rs`, beside `canvas_catalogue_drop` (`:448`)

```rust
/// 🎯️ The world point of one window's Canvas2d under `pointer` (window-body pixels), or of its view centre.
pub fn canvas_paste_world_point(window_id: &str, body: [f32; 2], pointer: Option<[f32; 2]>) -> Option<[f64; 2]> {
    UI_ENGINE.with(|cell| {
        let engine = cell.borrow();
        let hit = engine.scene_at(window_id, body[0] / 2.0, body[1] / 2.0)?;
        if hit.kind != semio_ui_declaration::ui::SurfaceKind::Canvas2d { return None; }
        let tree = engine.tree(window_id)?;
        let UiNode::ComponentScene(scene) = &tree.node(hit.node)?.spec.0 else { return None };
        let [x, y] = semio_renderer_wgpu_shell_doc_open::media_route::paste_client_point(pointer, [hit.rect.x, hit.rect.y, hit.rect.w, hit.rect.h]);
        let (viewport, _) = semio_renderer_wgpu_scene_render::canvas_state_snapshot(&scene.surface_id);
        let (x, y) = viewport.screen_to_world(x, y, hit.rect);
        Some([f64::from(x), f64::from(y)])
    })
}
```

Export it from the engine crate (next to `canvas_catalogue_drop`) and `canvas_state_snapshot` from the scene render crate. If that crate must not depend on shell-doc-open, mount `media_route` in a lower crate both use.

### 4. Shell: drop and paste enter one function (`ST/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs`)

`ST/🫧️surfaces/🧵️shell-async-runners/🦀️.rs:141` add `Media(RoutedDrop),` to `ShellIoCompletion`, with

```rust
pub struct RoutedDrop {
    pub ports: Vec<semio_renderer_wgpu_shell_doc_open::media_route::MediaPort>,
    pub window_id: String,
    pub controller_id: String,
    pub point: Option<[f64; 2]>,
    pub media: semio_renderer_wgpu_shell_doc_open::media_intake::RoutedMedia,
}
```

In `drain_host_window_lifecycle` replace both file loops (native `:167-176`, wasm `:182-186`) by collecting `Vec<MediaHandle>` and the drop point, then:

```rust
fn insert_or_open(&mut self, files: Vec<MediaHandle>, pointer: Option<[f32; 2]>) {
    let ports = self.docs.session.as_ref().map(|session| media_ports(&session.app)).unwrap_or_default();
    let under = pointer.and_then(|[x, y]| self.input.retained_window_at(x, y));
    let window_id = under.clone().or_else(|| self.windows.active_window_id.clone());
    let point = window_id.as_deref().and_then(|window| {
        let body = self.input.retained_window_body_rect(window)?;
        let local = pointer.filter(|_| under.is_some()).map(|[x, y]| [x - body.x, y - body.y]);
        canvas_paste_world_point(window, [body.w, body.h], local)
    });
    let (Some(window_id), Some(point), Some(controller_id), false) = (window_id, point, self.docs.session.as_ref().map(|session| session.app.controller_id.clone()), ports.is_empty()) else { return self.open_media(files) };
    self.settle.submit_shell_io_future(async move {
        let media = route_media(&ports, files).await;
        ShellIoCompletion::Media(RoutedDrop { ports, window_id, controller_id, point: Some(point), media })
    });
}
```

`retained_window_at` is new beside `retained_window_body_rect` (`ST/🕹️input/⌨️keyboard-and-palette/🦀️.rs:41`): `self.retained_hit_windows.values().find(|(_, body)| body.contains(x, y)).map(|(window, _)| window.clone())`.
`open_media` is the removed code: push to `opening.dropped_sources` / `dropped_files` and queue `OPEN_ARTIFACT_FILE`. The native open queue takes one file per action, as today.
wasm rows: `HostPickedFileRow` (`ST/🪝️window-actions/🖱️pointer-input/🦀️.rs:49`) gains `Option<[f32; 2]>`; `Row` gains `#[serde(default)] x: Option<f32>, #[serde(default)] y: Option<f32>`.

`ST/🚶️session/🧩️session-and-topology/🦀️.rs:18` add the arm `Some(ShellIoCompletion::Media(drop)) => changed |= self.place_media(drop),`:

```rust
fn place_media(&mut self, drop: RoutedDrop) -> bool {
    let RoutedDrop { ports, window_id, controller_id, point, media } = drop;
    for (name, maximum) in &media.refused {
        self.chrome.show_transient_notice(import_transfer_notice("import-size-limit", name, Some(*maximum), self.prefs.active_locale()), semio_framework::Severity::Warning, Some("shell.mediaClipboard.paste-size"));
    }
    let (targets, files): (Vec<usize>, Vec<DroppedSource>) = media.placed.into_iter().unzip();
    let markup = ports.iter().any(|port| port.mime_types.iter().any(|mime| mime == SVG_MEDIA_TYPE));
    for step in plan_dropped_files(&files, point, markup) {
        match step {
            DroppedStep::Paste { mut texts, placement } => {
                let first = texts.remove(0);
                let mut fragment = vec![
                    ("schema".to_string(), DslValue::String("text.plain".into())),
                    ("mediaType".to_string(), semio_framework::MediaType { class: semio_framework::MediaClass::Text, form: semio_framework::MediaForm::Document }.to_value()),
                    ("dslText".to_string(), DslValue::String(first)),
                    ("sourceApp".to_string(), DslValue::String("system-clipboard".into())),
                    ("label".to_string(), DslValue::String(String::new())),
                ];
                if !texts.is_empty() { fragment.push(("dslTexts".into(), DslValue::Array(texts.into_iter().map(DslValue::String).collect()))); }
                let mut args = vec![("windowId".to_string(), DslValue::String(window_id.clone())), ("fragment".to_string(), DslValue::object(fragment))];
                if let Some(([x, y], anchor)) = placement {
                    args.push(("position".into(), DslValue::Array(vec![DslValue::float(x), DslValue::float(y), DslValue::float(0.0)])));
                    args.push(("anchor".into(), DslValue::String(anchor.into())));
                }
                self.settle.deferred_actions.push(ActionDescriptor { controller_id: controller_id.clone(), action: "paste".into(), args: Some(DslValue::object(args)) });
            }
            DroppedStep::Import { source, at } => {
                let file = &files[source];
                let contents = format!("data:{};base64,{}", file.mime_type, semio_framework_io_base64::base64_standard_encode(&file.bytes));
                let args = at.map(|[x, y]| DslValue::object([("x".to_string(), DslValue::float(x)), ("y".to_string(), DslValue::float(y))]));
                self.opening.begin_import_transfer(PickedImport { controller_id: controller_id.clone(), import_action: ports[targets[source]].action.clone(), args, multiple: false, opened: vec![OpenedFile { name: file.name.clone(), contents }], refusal: None }, &self.docs, &mut self.chrome, self.prefs.active_locale());
            }
        }
    }
    for file in media.unrouted { self.open_media(vec![file]); }
    true
}
```

### 5. Browser paste

Page (`T/🌐️browser-host/🟦️.ts` canvas `paste` listener, apply together with the Rust door): for EVERY paste event post `{ kind: "host-paste", text, files }` (`files` = every file item held by `pickedFiles.hold`, `text` = `text/plain`), and keep `paste-image-data-url`/`paste` only while a text or ink editor has focus. Contract, transport and `📨️receive` gain `host-paste` → `semioWgpuHostPaste(json)` exactly like `host-file-drop`.

Rust: export `semio_wgpu_host_paste` in `T/🧊️renderer/🦀️.rs`; `note_host_paste_json` stores `(Option<String>, Vec<HostPickedFileRow>)` in `HostWindowLifecycle`. In `dispatch_session_command_with_view`, on wasm, an owner `paste` without `fragment`/`systemText` must be parked in `docs.workspace_paste_web: Option<(CommandInvocation, ViewModel)>` instead of binding at once (the key chord is admitted before the page's paste event, so the message arrives next). The drain resolves it:

```rust
if let (Some((text, rows)), Some((mut invocation, view))) = (host::take_host_paste(), self.docs.workspace_paste_web.take()) {
    let ports = self.docs.session.as_ref().map(|session| media_ports(&session.app)).unwrap_or_default();
    let retained = self.docs.workspace_clipboard.as_ref();
    if media_paste_takes_text(&ports, retained.map(|fragment| fragment.dsl_text.as_str()), text.as_deref(), rows.len(), retained.is_some()) {
        if let Some(text) = text { invocation.arguments.insert("systemText".into(), DslValue::String(text)); }
        self.resume_web_paste(invocation, view);
    } else {
        self.insert_or_open_pasted(rows, self.input.last_pointer);
    }
}
```

`resume_web_paste` = `bind_workspace_paste` then the rest of `dispatch_session_command_with_view` (like `resume_workspace_paste`, `:83`). `insert_or_open_pasted` = `insert_or_open` without the open fallback: unrouted and no placed file → notice `shell.mediaClipboard.paste-type` (EN "This kind of file cannot be inserted here." / DE "Diese Dateiart lässt sich hier nicht einfügen."). `last_pointer: Option<[f32; 2]>` is a new field of `ShellInputState`, set by the pointer-move route. A context-menu Paste raises no paste event: it keeps pasting the retained fragment only.

### Check after applying

`cargo` tests of the two twins; `🔬️wgpu-chrome-parity-constants` (`take_host_picked_files` row shape) and `🚪️wgpu-host-door-remainder:188` (`neither_renderer_accepts_an_os_file_drop`: its premise, that no renderer takes OS drops, is already stale; rewrite it as a parity law); browser walk: drop 1 PNG, 3 SVG (one undo), a `.semio` file (opens), an oversized PNG (notice), `Cmd+V` of a screenshot.

## One undo step per drop: several files in one paged natural-file operation

2026-12-23, read from source. `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `R` = `M/📺️renderer/🧑‍🎨engine`, `PL` = `M/🔌️plugin`.

### Can an action receive several natural files today? No

| Fact | Where |
|---|---|
| The picker multi-selects, but the host sends one file, one operation, one edit after the other | `R/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🟦️.ts` (`sendNaturalFilesToActionV1`) |
| The guest holds one natural source per instance; the next file replaces the settled one | `PL/⚛️reactor/🚪️lifetime/🦀️.rs:519-525` |
| One declaration per source: action, one extension of `accept`, one media type | `PL/🧵️instance/🎟️natural-publication/🦀️.rs:251`, `PL/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs:229-242` |
| Bounds: per source `FileActionSpec.maximum_bytes`, transport 512 MiB, pages of 64 KiB, 16 per turn. No count bound, no total over several picked files | `PL/📜️declaration/🎞️media/📥️original-media/🪪️natural-source-gate.rs:4-8` |
| The job feeds `push` in slices, then calls `finish` once per bounded step until it returns the mutations; cancel is checked before every slice | `…/🗂️natural-file-and-media-artifacts/🦀️.rs:325-386` |
| Only bim and gis declare file actions. `importImage` is a data-URL job | `FILE_ACTIONS`, `PL/📜️declaration/🪟️surface/✏️artifact-editor-trait/🦀️.rs:630` |

### Design: no new transport. One source = the files' bytes joined; the action arguments list them

**Argument shape** (an action that declares `fileMaximumCount` > 1 always gets `files`, also for one file):

```
{ …the action's own args (x, y when a drop or paste point is known),
  files: [ { name: string, mediaType: string, byteLength: integer }, … ] }   // order = byte order
source bytes = file 1 ‖ file 2 ‖ …            declaration.extension = the first file's; mediaType = fileMediaType
```

**Declaration** (hidden command args): `clipboardMedia`, `clipboardMediaBytes` (limit per file), `fileAccept`, `fileMediaType`, `fileMaximumBytes` (limit for the TOTAL), `fileMaximumCount`; and `FileActionSpec { action, accept, media_type, maximum_bytes: total }`.

**Applied in TypeScript** (inert until an app declares `fileMaximumCount`): grouping per action, one `requestFileOpen` effect per batch port holding all its files, `naturalFileActionV1`/`sendNaturalFilesToActionV1` join and list them, refuse by name what is over the total, the count or the accept list. Also fixed: the paged route opened a picker for a dropped or pasted file instead of using it.

**What an app must add (Rust, not done):** the `FileActionSpec` and `file_action_stream` that splits by `files[i].byteLength`, decodes one file at a time across `finish` steps (decode must be sliced: one `finish` call is one scheduler step), appends each file's mutations, leaves a failing file out and names it in the single notice (`NaturalFileNotice`: 8 params of 256 bytes, so names are joined and truncated, with a count), and returns one `Vec<Mutation>`. Cancel and crash publish nothing, because nothing is published before `finish` returns. No open transaction, no step ids.

**Recommended small framework helper (not written):** `BatchNaturalFileStream<T>` beside `NaturalFileStream` in `…/🗂️natural-file-and-media-artifacts/🦀️.rs`: parses `files` from the args, owns the splitting, the per-file failure list and the notice, and takes a per-file `NaturalFileStream<Vec<Mutation>>` factory, so draw, raster and the PDF action share it. Fixture: the argument shape above plus chunk boundaries that cross a file boundary.

**Limits that remain**
- One edit holds every image of the batch. While pixels are inline in mutations the atomic edit bound applies (`F/📡️replication/🚪️io/💾️binary/🔗️causal/🧩️atomic-group.rs:17`), so the app must leave out, by name, what does not fit, until the image references above land.
- Memory holds up to the total while decoding.
- wgpu has no paged file-action route at all (no reader of `fileAccept` under `R` in Rust): the wgpu edit above imports by data URL, one file per step, until that route exists there.
- Apps without `fileMaximumCount` keep today's behaviour: SVG and small PNG share a paste, other files are one step each.
- Own layer fragment against a picture: the fragment wins when the clipboard text equals the retained fragment's text lane (same shell). A copy made in another window has no retained fragment here and is not recognised.

## Draw image batch, wgpu paged route, native clipboard images (prepared 2026-12-23 00:30; nothing compiled or run)

`ED` = `S/✏️editor`, `FN` = `M/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts`, `NF` = `E/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action`, `ST`, `E`, `R`, `T` as above.

### Failures and open points

1. **The framework half is in flight by another worker.** `FN/📚️batch-stream/` (splitter, `BatchNaturalFileStream`, fixture, Rust and TS tests) and `ED/🎮️commands/📥️import-pdf/🧵️stream/` use `FileActionSource{byte_length, seed, selection}`, `input_room`, `work`, `finish(context)`, `take_selection`. At 00:25 the trait (`FN/🦀️.rs:325`), `FILE_ACTIONS` signature (`ED` trait `:630`), the `semio_plugin` re-exports and the `file-import.batch.*` notices did not have them yet. The image consumer below compiles only after that lands. My own splitter duplicated theirs and is deleted.
2. **Truncated source:** theirs refuses the whole operation (`file-import.batch.length`, `total != source_bytes`) instead of leaving out the one cut entry. Kept: a short source means the listing and the bytes disagree. Oversized and empty entries are left out by name.
3. **One `finish` turn of an image** runs up to 4,096 decoder items; progress during decoding is step count, not a percentage.
4. Every asset still carries inline samples; the 16,777,216-pixel budget per gesture does not make the edit fit the 2 MiB peer bound (A1 above).

### (a) Splitter

Theirs: `FN/📚️batch-stream/🦀️.rs` (`batch_file_entries`: count and total before the first byte). Tests, not run: `FN/📚️batch-stream/🧪️tests/🔬️unit/{🦀️.rs,🟦️.ts}`.

### (b) Image job: new `ED/🎮️commands/📥️import-image/🧵️stream/🦀️.rs` (unmounted), test `…/🧵️stream/🧪️tests/🔬️unit/🦀️.rs`

Needs step 1 of "Image media type" above (`image_content_mime`). Exact edits:

1. `ED/📦️packages/🦀️rust/Cargo.toml` `[dependencies]`: add `semio-framework-hash = { workspace = true }` and `semio-s-artifact-draw-drawing-style = { workspace = true }`.
2. `ED/🦀️.rs`, beside the other command mounts:

```rust
#[path = "🎮️commands/📥️import-image/🧵️stream/🦀️.rs"]
pub mod import_image_stream;
```

3. `ED/🖥️play-app/🦀️.rs`, `impl ArtifactEditor for DrawingPlayApp` (merge with the PDF rows if they are there):

```rust
    const FILE_ACTIONS: &'static [semio_plugin::FileActionSpec] = &[crate::import_image_stream::FILE_ACTION];

    fn file_action_stream(action: &str, args: Option<&semio_plugin::DslValue>, snapshot: &Self::Snapshot, source: &semio_plugin::FileActionSource<'_>) -> Result<Box<dyn semio_plugin::NaturalFileStream<Vec<Self::Mutation>>>, semio_plugin::MediaError> {
        match action {
            crate::import_image_stream::ACTION => crate::import_image_stream::stream(args, snapshot, source),
            _ => Err(semio_plugin::MediaError::NotImplemented),
        }
    }
```

4. `ED/🛂️manifest/🦀️.rs` (`importImage`): `.with_args(semio_plugin::ActionArgDef::media_clipboard(&[…], 67_108_864))` becomes `.with_args([semio_plugin::ActionArgDef::media_clipboard(&["image/png","image/jpeg","image/svg+xml"], 67_108_864), crate::import_image_stream::file_args()].concat())`.
5. Pickers: `ED/🎮️commands/📥️import-image/🦀️.rs` `picker(…)` gets a `multiple: bool` (`request_at` passes `true`, `request_replacement` `false`); `ED/🧾️bounded-commands/🦀️.rs:187` `multiple:false` → `multiple:true`.
6. `S/🧬️schema/📢️fault-notices/🦀️.rs`, two rows:

```rust
            ("drawing.import.image-unreadable", LocalizedLabel::native("This file is not a PNG or JPEG picture that can be read.", "Diese Datei ist kein lesbares PNG- oder JPEG-Bild.")),
            ("drawing.import.image-pixel-limit", LocalizedLabel::native("The pictures of one import may have 16,777,216 pixels together.", "Die Bilder eines Imports dürfen zusammen 16.777.216 Pixel haben.")),
```

7. The data-URL `importImage` job stays for the agent lane and for wgpu until section 2 lands. Check that the args bridge ignores the four `file*` defaults on that lane.

### 2. wgpu: the paged route

**Drop point: winit 0.30.13 does not report it** (pinned source, `rust-windowing/winit` tag `v0.30.13`; no crate sources are on this machine):
- Windows `src/platform_impl/windows/drop_handler.rs:83,109,137`: `_pt` of `DragEnter`, `DragOver`, `Drop` is unused; no position is sent.
- macOS `src/platform_impl/macos/window_delegate.rs:370,399`: neither method reads `draggingLocation`.
- X11 `src/platform_impl/linux/x11/event_processor.rs:488`: the `XdndPosition` coordinates are commented out.
- Wayland: no file drag-and-drop at all (`…/linux/wayland/seat/mod.rs` has no data device).
- `src/event.rs:180`: `DroppedFile(PathBuf)` only.

So native drops land at the **view centre of the active window**. Possible without a new dependency, not written: ask for the pointer when the drop arrives (`GetCursorPos`+`ScreenToClient`, `NSWindow mouseLocationOutsideOfEventStream`, `XQueryPointer`).

New files (unmounted):
- `NF/🦀️.rs`: declaration reader and planner (which files, which operation, `files` listing). Fixture `NF/🧫️fixtures/🔣️.json`, tests `NF/🧪️tests/{🦀️.rs,🟦️.ts}`.
- `ST/📂️doc-open/📎️natural-action/🦀️.rs`: native task (joined reader, progress, cancel on drop).

Edits:

1. `ST/📂️doc-open/🧬️component/🦀️.rs`: with the two mounts of section 1 add

```rust
#[path = "../../../../../../🏛️ShellHost/⚡️host-effects/📥️document-load-effects/📚️natural-file-action/🦀️.rs"]
pub mod natural_file_plan;
#[cfg(not(target_arch = "wasm32"))]
#[path = "../📎️natural-action/🦀️.rs"]
pub mod natural_action;
```

`Cargo.toml` of the crate: `semio-os-kernel = { workspace = true }` if absent.

2. `E/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs`, after `import_native_pdf_source` (`:459`):

```rust
    /// 📎️ Sends the joined files of one declared import action to a live instance; `notice` receives the guest's words.
    #[cfg(not(target_arch = "wasm32"))]
    #[allow(clippy::too_many_arguments)]
    pub async fn send_native_natural_action(
        &self, instance: u32, declaration: semio_framework::kernel::NaturalSourceWireDeclaration,
        action: semio_framework::kernel::NaturalSourceWireAction, source: impl std::io::Read, extent: u32,
        cancel: &semio_framework_async::CancelToken, notice: &mut Option<Vec<u8>>, progress: impl FnMut(u64, u64),
    ) -> Result<bool, String> {
        use semio_framework::kernel::{CommandIngressStatus, NaturalSourcePrepare};
        let ProgramBridgeBackend::Wasm { client, .. } = &self.backend;
        let prepare = NaturalSourcePrepare { instance_id: instance, seq: semio_renderer_wgpu_kernel_protocol::next_seq()?, declaration, extent, action: Some(action) };
        let told = std::sync::Arc::new(std::sync::Mutex::new(None));
        let heard = told.clone();
        let done = super::native_natural_source::stream(prepare, source, move |event, closing| {
            let heard = heard.clone();
            async move {
                let request = client.exchange_original_media(instance, event);
                let outcome = if closing { request.await } else {
                    match semio_framework_async::select2(cancel.cancelled(), request).await {
                        semio_framework_async::Either::Left(()) => return Err("natural-source.cancelled".to_owned()),
                        semio_framework_async::Either::Right(outcome) => outcome,
                    }
                }.map_err(|error| error.to_string())?;
                wasm_program_exchange::observe_ephemeral(instance, &outcome.frames).await;
                if let CommandIngressStatus::NaturalSourceAck(ack) = &outcome.command_ingress {
                    if let Some(packed) = &ack.notice { *heard.lock().map_err(|_| "natural-source.notice".to_owned())? = Some(packed.clone()); }
                }
                Ok(outcome.command_ingress)
            }
        }, || !cancel.is_cancelled_now(), progress).await;
        *notice = told.lock().map_err(|_| "natural-source.notice".to_owned())?.take();
        done.map(|ack| ack.is_some())
    }
```

`🎞️original-media/📂️natural-source.rs:59` gives every crossing 300 s; a 64-image decode must answer `Pending` inside it or the deadline has to restart on each `Pending`.

3. `ST/📂️doc-open/🏛️space-admin-and-settle` `OpeningState`: add `pub natural_actions: Vec<natural_action::NaturalActionTask>`. Poll it where `poll_original_media` is polled (`ST/🖐️pointer/🎬️shell-actions/🦀️.rs`): `answer.take()`; on `Some((outcome, notice))` word `notice` through the fault-notice path that natural opens use, show `action-file-failed` on `Err`, remove the task; else repaint when `progress` changed. Task manager (`import_task_nodes`): one row per task as `native_original_media::task_nodes`, `IMPORT_TRANSFER_CANCEL_ACTION` with its `id` calls `cancel.cancel_now()`.
4. Picker (`ST/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs:282`, native arm, after `queue_original_media`): if `natural_file_plan::natural_file_action(app, &import_action)` is `Some(spec)`, select with `ui_host::select_native_paths(NativeFileDialogRequest::open(extensions of spec.accept, spec.maximum_count.is_some() && multiple))`, stat each path into a `NaturalFileItem { handle: path, name, media_type: String::new(), size }`, `plan_natural_files(&spec, args.as_ref(), items)`, one `start_natural_action(id from import_transfer_next, …, extent as u32, files)` per operation, `left` worded with `import_transfer_notice`.
5. Drop and paste (section 1, `media_intake`): `route_media` takes `paged: &[Option<NaturalFileAction>]` (parallel to `ports`); for `MediaFileRoute::Import` whose `paged[port]` accepts the file's extension or type, push `(port, NaturalFileItem { handle: file, name, media_type: mime_type, size })` to a new `RoutedMedia::paged` and do not read the bytes. SVG stays in the paste group (not in `accept`). In `place_media`, group `paged` by port, pass `{x, y}` of the drop point as `args`, plan, start. This replaces the data-URL `DroppedStep::Import` for every declared action, so one drop is one undo step.
6. Browser. `T/🐚️plugin-bridge/🟦️.ts`, `WgpuJsBridge` and its object:

```ts
  readonly sendNaturalFileAction: (instanceId: number, declarationJson: string, actionId: string, args: Uint8Array, size: number, read: (start: number, end: number) => Promise<Uint8Array>, progress: (completed: number) => void, notice: (packed: Uint8Array) => void, signal: AbortSignal) => Promise<void>;

    sendNaturalFileAction: (instanceId, declarationJson, actionId, args, size, read, progress, notice, signal) =>
      handle.sendNaturalSourceAction!(instanceId, JSON.parse(declarationJson), { id: actionId, args },
        { size, slice: (start = 0, end = size) => ({ arrayBuffer: async () => (await read(start, end)).slice().buffer }) as Blob },
        { signal, progress, notice }),
```

Rust wasm side: `ProgramBridgeEntry::send_natural_action` calls it with a `Closure` that reads `[start, end)` across the page tokens (`read_picked_range`, `🌐️open.rs:70`, per token) and returns a `Promise`; args packed with `encode_wire_value`; an `AbortController` per task; release the tokens when it settles. The same `media_intake` split feeds it. No data URL is built on either platform.

### 3. Native clipboard images

**No new dependency is needed.** `arboard = "3"` (`…/🖱️ui/🎯️targets/🧊️wgpu/🧭️hosting/📦️packages/🦀️rust/Cargo.toml:55`) has default features, so `image-data` is **already enabled** and locked: `Cargo.lock` arboard 3.7.0 already lists `image`, `objc2-core-graphics`, `windows-sys 0.61.2`, `x11rb`. Enabling pulls in nothing further. `wayland-data-control` (`wl-clipboard-rs`) is not enabled and not locked.

`arboard::Clipboard::get_image` (tag `v3.7.0`) reads macOS `NSPasteboardTypeTIFF` (`src/platform/osx.rs:224`), Windows registered `PNG` else `CF_DIBV5` (`windows.rs:625`), X11 `image/png` (`x11.rs:1047`, 4 s timeout, no size bound), and decodes to unbounded RGBA in one blocking call. It may only run inside the isolated, memory-capped helper process that already reads text (`📋️native-read`), never on the UI or a job thread.

| Platform | Possible how | Open |
|---|---|---|
| macOS | helper (`📋️native-read/🍎️child.rs`) asks `dataForType:` for `public.png` (`NSPasteboardTypePNG`), else `public.jpeg`, and writes the file bytes with a new image tag into the bounded pipe (cap 64 MiB; raise `APPKIT_ADDRESS_SPACE_ALLOWANCE` accordingly); no decode in the host | TIFF-only sources: `get_image` in the helper + `semio_framework_pixels` PNG encode (adds that first-party crate to the helper's crate) |
| Windows | helper (`🪟️windows-read`) reads `RegisterClipboardFormatW("PNG")` the same way | sources that offer only `CF_DIB`/`CF_DIBV5` (PrintScreen): same `get_image` fallback |
| Linux X11 | the own adapter (`🐧️linux-read`) requests target `image/png`, 8-bit, INCR as for text but without the UTF-8 check, own byte cap | none beyond writing it |
| Linux Wayland | through XWayland only, with the row above | pure Wayland: needs `wayland-data-control` = new dependency, so **open** |

Then `ClipboardContent` gains the encoded file (`ImageFile { media_type, bytes }`; `ImageRgba8` has no producer), and native paste hands it to `insert_or_open` as one `NaturalFileItem` with in-memory bytes, so it takes the same route as a drop. Not written.

## Large photos (24 to 50 megapixels): state on 2026-12-23 and the way (read from source; nothing run)

**Failures.** 24 to 50 MP is refused. The live single-file route says nothing useful: the decoder refusal becomes `drawing.internal.invariant` "Image decoder work refused". And the limit that bites first in a shared drawing is far below 16.7 MP: assets are inline samples (4 bytes a pixel) against a 2 MiB atomic group and 256 KiB messages (multi-user agent).

### What changed since the sections above

| Part | Now | Still missing |
|---|---|---|
| Decoders | PNG and JPEG admit 64 Mpx (`MAXIMUM_PNG_PIXELS`, `MAXIMUM_JPEG_PIXELS`), JPEG working 1.5 GiB; both can write a `PagedRaster` | `ImageDecodeJob` and the raster contract `MAX_IMAGE_PIXELS` stay at 16 Mi |
| Tiles | unchanged: side 16,384, 64 Mpx, `TileWriter::blank` writes one tile at a time, block order (16×16 tiles) | |
| Hub | blob frames are handled on the document socket, envelopes naming an absent image are refused (`🌎️hub/🏗️bootstrap/🔌️document-socket/🫧️blob/🦀️.rs`) | |
| Client | | nobody sends `BlobRequest`/reads `BlobReply` (actor, worker, folder save); no TS frame codec |
| Reference | `ImageReference` line unchanged | no mutation leaf declares `references`; no byte-file reference (originals), no scaled levels, no preview decode |

So failure 1 above is now "client side only".

### Way, within per-turn limits

Ingest needs **no new row-fed encoder**: decode into `PagedRaster` (random access), then `TileWriter::blank` and copy one tile per turn (≤64 KiB) through `oriented_source`. Band decoding only lowers the memory peak (whole raster: 200 MB at 50 MP) and can come later (PNG has scanlines, JPEG has no band output).

1. Theirs: client blob upload and fetch (both languages), then `references` on leaves.
2. Theirs: byte-file reference, so the original file is the asset's second root (exports, JPEG pass-through).
3. Ours, one change after 1: asset `{width,height,root}` (table above), ingest as described, `MAX_PIXELS` → 67,108,864, side ≤ 16,384.
4. Preview first: a JPEG DC-only (1/8) decode in `📸️jpeg/📥️decode` is the cheap one; PNG shows tiles as they are written. Needs a progress/preview channel on `BatchFile` (today none, see the batch plan). Never stored as the asset: no silent downscaling.

### Possible now: say the largest size (apply with the draw batch)

`S/🧬️schema/📢️fault-notices/🦀️.rs` (replaces the `image-pixel-limit` row prepared in `📚️plan-batch-files.md`):
```rust
            ("drawing.import.image-pixel-limit", LocalizedLabel::native("Too many pixels: one import takes 16.7 million together, for example 4729 × 3547 or 5016 × 3344. Scale larger photos down first.", "Zu viele Pixel: Ein Import nimmt zusammen 16,7 Millionen auf, zum Beispiel 4729 × 3547 oder 5016 × 3344. Verkleinere größere Fotos vorher.")),
```
The picture's own size cannot be named: batch failure codes carry no parameters.

Single-file route, so that it gives that notice: in `📷️png/📥️decode/🦀️.rs` and `📸️jpeg/📥️decode/🦀️.rs` turn the literals "PNG/JPEG pixel limit exceeded" into `pub const PIXEL_LIMIT:&str`; in `🖼️image/📥️decode/🦀️.rs` add `pub const IMAGE_PIXEL_LIMIT:&str="Image pixel limit exceeded";` and in the `"png"`/`"jpeg"` `map_err` matches the arm `…DecodeError::Invalid(PIXEL_LIMIT)=>ImageDecodeError::Invalid(IMAGE_PIXEL_LIMIT)`; in `I/🧵️admission/🦀️.rs`
```rust
   let (progress,receipt)=result.map_err(|error|if error==semio_framework_pixels::image_decoding::ImageDecodeError::Invalid(semio_framework_pixels::image_decoding::IMAGE_PIXEL_LIMIT){Fault::from("drawing.import.image-pixel-limit")}else{Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Image decoder work refused")})?;
```
TS decode twins: the same constant. Test: a PNG header of 4097×4096 gives that code on both routes (the stream test already has the header cases).

## Open: clipboard and drop

- Native clipboard TIFF (macOS screenshots) and DIB/DIBV5 (Windows) fallback when no PNG is on the clipboard: **open**, not prepared (needs bounded decoders for both).
- Native drop lands at the **view centre** of the active window (winit gives no drop point). Browser drop uses the pointer.
