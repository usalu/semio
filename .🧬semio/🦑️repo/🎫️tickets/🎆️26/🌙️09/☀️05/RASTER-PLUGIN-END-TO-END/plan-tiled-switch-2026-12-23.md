# Tiled switch plan, brought up to date (2026-12-23)

Read-only pass. Nothing built or run except `patch --dry-run` (and an apply into a scratch copy). Replaces "Switch plan (S6, S7)" in `notes-missing-tiles-2026-12-22.md`.

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `H` = `.../🖨️raster/🔨️modules/🏠️host/🧰️owned`, `P` = `🧰️framework/🔨️modules/🔲️pixels`, `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`. File names mean their `🦀️.rs`. Crate names drop `semio-s-artifact-raster-raster-`.

## 0. What changed since the old plan

- Done: A (derived inverses off wire and log, `stroke-history` law), B (`image-storage` admission), C (materializer kernels). S4a/S3 folder blobs and native and React guest hosts built (folder notes). Not done: D, the switch, client upload.
- The limit that binds is not 16.7 MP. `IMAGE_BYTES_BUDGET` is 3/4 of the document archive, counted in base64. The archive was raised on 2026-12-23 to 80 MiB (`EDIT_MAXIMUM_BYTES` 64 MiB + 16 MiB), so the budget is 60 MiB: **about 11.8 MP for all images of a document together** (first written here as 2.3 MP). Sync is bounded separately: one operation carries 262,144 bytes, so an image above about 64,500 pixels does not sync.
- Three findings change the order: (1) a raster command cannot await a blob write (section 4); (2) a shared space refuses every batch with `references`, so switching before client upload would break painting there, which works today; (3) the materializer does not yet cover five things raster does (section 2).

## 1. Where image bytes are read or written (non-test)

Holder today: `SemioImageSnapshot.frames[].rgba8` as the local owner of `RasterAssetChild`; in mutations and diffs, whole snapshots. R reads, W writes or constructs.

| Crate | File | Use |
| --- | --- | --- |
| model | `X/🧬️schema` (`semio_image_from_rgba8`); `🖼️asset-content-and-patch` (mint, adopt, `raster_image` clones all); `🖼️image-payload` (`RasterImagePayload`); `🔑️content-hash` (SHA-256 over pixels) | R W |
| model / io | `X/🚪️io/📝️text/📸️snapshot/📦️record` and `🪄️paged-transform/🖼️assets`; `🪶️sqlite/📸️snapshot`; `💾️binary/📸️snapshot/🛬️paged` | R W codec |
| diff | `X/🧬️schema/🔺️diff/🖌️repaint-canvas` (`canvas`, `canvas_view`, `painted`, `reshaped`, region); `🌲️layer-tree-apply` (mint on apply, pixel regions); `🧮️inverse-and-absorb` (clones base image); `🧱️delta-model` (`RasterAssetsDelta`) | R W |
| diff / io | `X/🚪️io/📝️text/🔺️diff`; `📝️text/🧬️mutations/image.rs`; `💾️binary/🧬️mutations/{original,borrowed}.rs` | R W codec |
| mutations-pixels | `🖌️paint-stroke`, `🪣️fill-region`, `🫗️fill-selection`, `🌈️apply-filter`, **`🌈️gradient-fill`**, **`🖌️retouch-stroke`**, `🔄️transform-image`, `🔲write-pixel-region`, `🖌️pixels/🧮️kernel-job`, `🖇️add-layer-asset/↩️inverse`, `🗂️remove-layer-asset/↩️inverse` | R W |
| host-pixel-pipeline | `H/🔲️pixel-source`, `🔲️pixel-compute` (incl. kernel jobs), `🔲️pixel-result`, `🔲️pixel-publication` and `🧱️region-inverse`, `🖼️image-copy`, `🖼️asset-publication` | R W |
| host-retirement-bounds | `H/🧬️snapshot-clone` (+`📜️demands`), `♻️retirement`, `📐️bounds-census`, `🧱️retirement-bounds` | byte clone, census |
| io | `X/🚪️io/🎞️scene-projection` (PNG base64 of every asset for both hosts), `🪪️asset-and-kind` | R |
| io-media-bridge | `🧩️composite-and-media` and `🧵️prepare`, `🧵️work`; `🖼️media-bridge`; `🌉️semio-bridge` | R W; compositor needs contiguous images |
| io-formats | `🏭️format-bridges/🏛️vector-and-gif-bridge`; export serializers (png, bmp, tiff) through `raster_composite_image` | R W |
| import-ingress | `X/✏️editor/🎞️reserved-import/🪜️base64` (decode), `📏️image-storage` (budget) | W |
| editor | `✏️editor/🎞️reserved-import` (`AddLayerAsset`), `🖥️app` and `🔌️app-assembly` (`raster_composite_media`), `🎯️selection`; `📬️store-preparation` (folds mutations) | R W |
| editor-clipboard | `📋️clipboard/🖼️source`, `🖼️selected`, `📌️paste` | R W |
| editor-panels | `📌️panels/🔍️inspection`, **`🎛️parameters`** (histogram) | R |
| editor-draft-preview | **`🫧️draft-preview`** (filters the image live) | R |
| editor-commands / -2 | `🎭️mask-from-selection/🧵️work`, `🥞️flatten-layers/🧵️work` (flatten and merge), `🎬️set-active-example`, `📤️export/🧵️work` (`RasterCompositeWork`), `🎯️select-pixels` (wand reads through pixel source) | R W |
| editor-geometry / commands | **`🖼️resize-image`**, **`🫳️transform-selection`** (read via `canvas`, emit `AddLayerAsset` with full pixels) | R W |
| editor-content-work | **`🔤️layer-content/🧵️work`** (renders text and shape, hashes, `AddLayerAsset`) | W |
| content-render | renders RGBA; no document read | W (buffer) |

Bold = added after the old plan. No pixel access: canvas, guides, clipping, layer transform, view aids. The list comes from name search plus reading the matching code; not every file was read whole. TypeScript twins and fixtures were not inventoried.

## 2. Mutations that change pixels

| Mutation or command | Materializer | Missing |
| --- | --- | --- |
| paint-stroke brush, eraser, **pencil** (brush, hardness 1) | `Operation(Stroke)` + selection | nothing for one leaf |
| paint-stroke on a mask | `Operation(AlphaStroke)` | `canvas()` first rewrites a mask to white + coverage; do that once at mask creation and import |
| paint-stroke with `split` (continuation) | **none** | needs the `original` image as a second input and `keep_strongest`. Add `Action::StrokePart{brush, original}`; `original` goes into `references()` |
| fill-region | `Flood` + selection | check `AlphaFill` in a flood (unverified) |
| fill-selection | `Operation(Fill / AlphaFill)` | nothing |
| apply-filter | `Operation(..)` or `Effect(..)` | nothing |
| gradient-fill, pixels | `Effect(Gradient)` | nothing |
| gradient-fill, mask | **none** (`MaskGradient`) | add `Action::MaskGradient` |
| retouch clone, **heal**, smudge, dodge, burn | `Retouch{..}` | nothing: `Heal` is in identity bytes and the fixture chain |
| transform-image rotate, crop | `Operation` | nothing |
| transform-image resize | `Resize{filter}` | drop `PixelOperation::Resize`; bilinear results change |
| write-pixel-region | **none** | delete the mutation as a forward and as the inverse (inverse is `set-layer-image`), or add `Action::Write` |
| edit on a layer with no image | - | input is a uniform root whose blob nobody has stored: add a helper in `🧱️tiles` that returns blank ref + root blob |
| text and shape add/edit, rasterize | none needed | author renders, tiles (`TileWriter`), sends `Ref`; `change-layer-content` only names keys |
| import, paste, flatten, merge, mask from selection, resize image, transform selection | none needed (author computes) | `AddLayerAsset{Ref}`; `Action::TransformSelection` exists if it should become an intent later |

No raster leaf implements `MutationKind::references()`. It must list result, stored inputs, mask blobs and `original`; without it nothing is secured. A line holds 8,192 bytes, about 100 images.

## 3. `step-d-asset-accessor.patch`

`patch -p1 --dry-run`: all 23 files apply, no rejects, no offsets reported. Not compiled. Change before applying:

- Add the readers it misses: `📋️clipboard/🖼️source` (uses `child.local_owner` field), `📌️inspection/🎛️parameters`, `🫧️draft-preview`; and `raster_image()` in the model, which still calls `local_owner` itself. Writers stay (`set-active-example`, record codec, composite-and-media, model) but should go through one `asset_from_pixels`.
- Give the accessor its final signature now: `asset_pixels(&RasterAsset, &dyn AssetSource) -> Result<Cow<'_, [u8]>, AssetPending>` plus `asset_extent`. The patch returns `Option<Arc<SemioImageSnapshot>>`, which would make every reader change twice. With the final signature the pending branch is written and compiled in round 1.
- Budget: `editor-commands` has 10,402 bytes (lib) and 4,069 (lib-test) left, `commands-2` is at 32 of 32 files, `model` lib-test has 459 lines left. Do not add files or tests to those three.

## 4. How a guest writes tiles

Effects and hosts exist: `Host::blob_write(media_type, bytes)` / `blob_load(hash)` (`M/🔌️plugin/🌐host`) -> `RequestRegistry::request` -> `Effect::BlobWrite{req}` -> native `settle_guest_blobs` (`…/🌉️ProgramBridge/…/🧳️wasm-program-exchange`) -> `semio_framework_blob_folder::guest_write` -> `Event::Completed` (browser: `answerGuestBlob` in `guest-blob-effect.ts`). The actor later copies the tree with `BlobFolder::secure` before writing an archive that names it.

The catch: `ArtifactCommandWork::step` is synchronous and gets no `Host`; `Emit.effects` cannot mint a request id. The route that exists is a task:

1. The command work reads resident tiles, runs `Materializer::start` / step (or `TileWriter`), with a `BlobHost` whose `store` collects new blobs. It reports `ArtifactCommandWorkStep::Progress`, is cancellable.
2. It completes with `Emit::task(AsyncTask::new(label, source, grant))`, which publication spawns (`spawn_task`, default 16 tasks per instance).
3. In the task, `ctx.host.blob_write(..).await` for tiles, then nodes, then the root. **This is where the gesture waits for receipts.** Writes may run in groups (1,024 request slots).
4. The task returns `TaskResolution::Command(commit)`. The commit command rechecks the input value id (the document may have moved), builds the mutation with `Witness{input, result}`, completes.

Problems with that route: a task has no progress or cancel door, and no raster or other plugin uses `AsyncTask` in production. The better form is a retained blob port: a `blob_write` twin of `blob_load_retained_inert_funded` (used by `ArchiveBlobRequest`) reachable from a command work, so compute, upload, progress and cancel stay one job. That is framework work (P2) and is the recommendation.

Loading is the other half and has **no trigger**: after open or a remote edit the guest must `blob_load` missing tiles and materialize `Derived` values. I found no hook after document load or `ApplyEnvelopes` that may spawn a task or job. P2 must provide one; until it exists the switch cannot work.

What the user sees while pixels are pending (design section 9): the last picture dimmed and hatched, or a checkerboard, a label on layer and layer list (also as text), "Updating layer: {done} of {total} tiles" / "Ebene wird aktualisiert: {done} von {total} Kacheln", Cancel / Abbrechen, "Waiting for parts of the image." / "Warten auf Teile des Bildes.". Move, opacity, undo stay usable; pixel tools queue. Between stroke release and receipts the live stroke preview must stay on screen (today's behaviour at that moment unverified).

## 5. Work packages

Round 1 is additive: every package leaves the workspace compiling; they touch disjoint trees and share one build.

| Pkg | Files | Compiles | Proof |
| --- | --- | --- | --- |
| P1 materializer gaps (section 2), blank ref | `P/🪄️materialize/**`, `P/🧱️tiles/**` | `semio-framework-pixels-tiles`, `-materialize` | extend fixture chain (split stroke, mask gradient, blank input, AlphaFill flood); TypeScript kernels + `sharp` + `@noble/hashes` |
| P2 guest blob port + load trigger | `M/🔌️plugin/**` | plugin crates and their tests | **first real guest round trip**: wasm guest writes and reads a tile, native and React host; cancel mid-write; open a document and get the trigger |
| P3 custody outside the guest: client upload `BlobQuery`/`BlobPut`, retry on `sync.blob-missing`, remove `local.blob-unsupported`, browser folder upload, wgpu web guest host, references on `LocalDocumentArchive` | `M/🏪️store/**`, `M/📺️renderer/**`, `🌎️hub/**`, dev vite plugin | store native, hub, renderer wgpu exchange/shell crates | two clients on one hub converge with an image; wrong hash refused; `@noble/hashes` reads stored files; vitest command rejection |
| P4 patched step D | files of the patch + three of section 3, new `X/🧬️schema/🖼️asset-pixels` | model, diff, mutations-pixels, io, io-media-bridge, host-pixel-pipeline, editor-session, -panels, -clipboard, -draft-preview, -commands, -commands-2, import-ingress, raster | existing suites unchanged, plus one law: no non-accessor `local_owner` read |

P2 and P3 both start at the wire contract; neither edits the other's tree. P2 is the go/no-go for round 2.

Round 2 is the switch: one window, nobody else in raster, workspace broken between first and last edit. Before anyone edits, the S1 owner writes the new types and signatures (asset value = `LayerImage`, mutation payloads with `Witness`, `AssetSource`), so S2-S5 write in parallel.

| Pkg (order of checking) | Files | Compiles |
| --- | --- | --- |
| S1 schema and snapshot codecs | `X/🧬️schema` (not `🔺️diff`, `🧬️mutations`), `X/🚪️io/{📝️text,🪶️sqlite,💾️binary}/📸️snapshot` | model, owned-map |
| S2 diff, mutations, their codecs, `references()`, `set-layer-image` | `X/🧬️schema/{🔺️diff,🧬️mutations}`, `X/🚪️io/{📝️text,💾️binary}/{🔺️diff,🧬️mutations}` | diff, mutations-layer-props, -pixels, -layers, mutations |
| S3 host: one materializer driver replaces pixel-source/compute/result/publication/copy; clone and census shrink; resident tile store | `H/**`, `✏️editor/🧠️session`, `📬️store-preparation` | host-retirement-bounds, host-pixel-pipeline, host, host-navigation, editor-session |
| S4 io readers and writers (source passed in; compositor still reads whole images of at most 16.7 MP from tiles) | rest of `X/🚪️io` | io-media-bridge, io, io-formats |
| S5 editor: commands emit refs through the P2 port, pending UI, new budget, EN/DE notices | rest of `✏️editor/**`, `👁️viewer`, `📢️fault-notices` | fault-notices, import-ingress, editor-*, viewer, raster |

Do not write inline-pixel code first and convert it: S2 and S3 replace `repaint-canvas`, `kernel-job` and the five host pixel files outright.

Round 3: T fixtures, examples, TS twins and test crates by hand (`*-tests`, `fixture-sweep`, `declared-inference`), one owner per crate. Proof: ids and roots for paint, fill, filter, gradient, retouch, transform, import, flatten, merge, text, undo; two stores painting one layer (both strokes kept, next edit stores it); delete one blob file and see pending; reopen; `sharp` composite check; 2 GiB ceiling on the driver.

Build rounds: 3 planned. Round 2 will not be one build: cargo stops at the first failing level of a chain about nine deep. Use `cargo check` level by level in the order S1-S5 and run one full build only at the end. Expect several correction passes (estimate, not measured).

## 6. Risks

1. No wasm guest has ever done a blob round trip; the await route from a raster command does not exist yet.
2. No load trigger after open or remote edit (none found; unverified).
3. Shared spaces: client upload and the hub code (not compiled) must work, or painting there is refused after the switch.
4. Web: wgpu web has no guest blob host, browser folder documents send no blobs, pinned guest blobs are never acknowledged. Reopen on another machine would stay pending.
5. Self-containment: clipboard across documents, document copy, space pack and archive export do not carry blob closures. No owner before; give it to P3.
6. Actor `secure` ordering has no test with real image trees; it runs on the actor turn without progress.
7. Memory: resident tiles plus contiguous compositor images in a 512 MiB guest; not measured.
8. Code size limits in three raster crates (section 3).
9. A layer edited concurrently stays `Derived` until edited again; every reader must handle pending.

## 7. Smaller alternative above 16.7 MP

No smaller route exists that lets a user **edit** above 16.7 MP. Raising `MAX_IMAGE_PIXELS` with inline pixels is useless (60 MiB budget, about 11.8 MP for all images together) and, even with pixels out of the log, a 32 MP layer is 128 MiB per copy while a fold holds several: too much for 512 MiB (estimate). Splitting a photo into several layers hits the same budget.

The one smaller thing that works is a **read-only large picture layer**: a new layer kind holding a `TiledImageRef`, imported band by band (S8a), composited and exported by bands for that layer only, shown through a small proxy. It can be moved, masked by layer transform, hidden, exported, not painted or filtered; "make editable" scales it to 16.7 MP.

| | Switch (recommended) | Read-only large layer |
| --- | --- | --- |
| Above 16.7 MP | only after S8a/b/c (the switch alone stops at 16.7 MP) | yes, view and export only |
| 11.8 MP document budget | gone | stays for all editable layers |
| Stroke cost, undo, sync size | tiles | unchanged |
| Needs P2, P3 | yes | yes |
| Needs materializer, atomic window | yes | no, additive |
| Cost later | - | a second image representation (the design rejected one) that the switch would delete |

**Recommendation: do the switch, not the read-only layer.** Run round 1 now; start round 2 only when P2 has moved a real tile through a real guest and the load trigger exists. Do not promise images above 16.7 MP from round 2; that is S8 (streaming decoders, tiled compositor, tile display) directly after it.

## Not verified

Nothing compiled or run. Not traced: how a retained command obtains an instance-scoped host; whether task effects raised in a turn outside `exchange` reach `settle_guest_blobs`; whether a load or remote-apply hook exists under another name; `AlphaFill` in the flood kernel; that the actor mounts the folder blobs for `guest_read`; TypeScript readers; current build state of the raster and hub crates. Crate headroom is taken from `notes-build-phase3-2026-12-23.md`.


## Addendum 2026-12-23: condition for the switch

**SQLite keeps the tile root.** A SQLite snapshot stores the child handle only. Once a document holds tile roots, that is data loss. The switch does not ship without the `tiles` column of `raster_asset` and its two tests (`sqlite_snapshot_raster_keeps_a_tile_root` in `🚪️io/🪶️sqlite/📸️snapshot/🧪️tests`, and "Raster keeps the tile root of an asset…" in its TypeScript twin). Written in `tiles-switch-stage1.patch`; the Rust test has not run.

## Addendum 2026-12-23: the sync limit, verified by reading

**Where.** `DOCUMENT_BACKBONE_OPERATION_MAXIMUM_PAYLOAD_BYTES = 262_144` (`🧰️framework/🔨️modules/📡️replication/🚪️io/💾️binary/🔗️causal/🦀️.rs:160`): the most diff and inverse payload bytes one operation of a backbone batch carries **together** (lines 335-339; TypeScript twin `🧮️backbone/🟦️.ts:24` and line 198). Raster takes 4,096 for the envelope (`X/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs:12-14`).

**Calculation.** 262,144 - 4,096 = 258,048 raw bytes; / 4 bytes per RGBA pixel = **64,512 pixels** (about 254 x 254). The 261,000 pixels written above earlier were wrong.

**What happens above it.**
- At admission the image enters the document and the person is told it "stays on this device and will not sync" (`image-storage`, `admit_exchange`). The editor does not know whether the document is shared.
- The document actor cannot decode the batch and rejects it before anything is relayed: **the other person sees the old state** and gets no message.
- The rejected edit is **not withdrawn** from the author's document (`reject_document_backbone` only publishes the outcome, unlike `refuse_oversized_batch`), so the two copies differ from then on.
- The author's message is the framework's, not raster's, and says the change was not applied although it stays on screen. Browser worker (`👷️worker/♻️artifact-lifecycle/🟦️.ts:175-179`): `local.backbone-capacity`, "Change not applied: too many changes are waiting to be saved" / "Änderung nicht übernommen: Zu viele Änderungen warten aufs Speichern" (`🖱️ui/🌐️i18n/🤝️collaboration/🟦️.ts:146, 401`). Native actor (`🔄️sync/🖥️native/🎭️actor/🎬️actor-construction-drive-and-commands/🦀️.rs`, `DocumentBackbone`): `local.backbone-malformed`, "it could not be read". Both are misleading.
- Native only: the rejection returns before `persist_operations`, so the folder log does not get the edit either.

**Not traced:** whether the guest's own encoder refuses first; what a later edit that builds on the missing one does on the other side; whether the folder archive saves the edit anyway. Nothing was run with two users. The switch removes the case for images (references are small); strokes and pixel writes stay bounded by the same figure.
