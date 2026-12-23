# Tile switch: stage one and the four parts (2026-12-23)

**Do not start these yet.** The accessor has to compile and its tests pass first; then S1 and stage one have to compile.

`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`, `H` = `…/🖨️raster/🔨️modules/🏠️host/🧰️owned`, `M` = `🧰️framework/🔨️modules/🔲️pixels/🪄️materialize`.

## State (re-cut against the live tree of 2026-12-23, evening)

Patches, in order, on a copy of the live sources (`prepare-check-copy.sh <r2> <new folder> <stage>` does all of it):

| Step | Holds |
| --- | --- |
| `step-d-asset-accessor-2.patch` (43 files) | the accessor; dry run on the live tree clean. A pending image is `{"digest","mime","pending":true}`, colour's form |
| `tiles-overlay.py` | from S1 on: mounts the blob port and the image tile commands, with the retry change; puts the two commands into their own crate (`tiles-image-tile-commands.patch`) and the blob port and request registry tests into test targets of the actor host (`tiles-actor-host-test-targets.patch`) |
| `tiles-switch-s1.patch` (15) | tile-backed assets, snapshot codecs, load from roots |
| `tiles-switch-stage1.patch` (24) | the layer value and witness types, the SQLite column |
| `tiles-switch-stage2.patch` (16) | the stored form of an unsettled value (framework `M` and raster) |
| `tiles-switch-testsplit.patch` (6) | two paged laws move from the model to the model-tests crate; the accessor law drops the carrier that moved |

All of it applies without a reject on a clone of the live sources, and `prepare-check-copy.sh` ran through to stage two (39 s). **Nothing is applied to the live tree or to r3, and no Rust was compiled**, neither the new crate nor the two new test targets. `tiles-switch-accessor*.patch` are the r3 versions and are superseded.

TypeScript on a clone with every patch: 53 of 54 over nine files; the fault-notice law fails 2 of 7 with and without the patches (13 identifiers without a notice, all in code already in the live tree). Access law 5 pass, image tile commands 1 pass, stored form and content publication pass.

### Crates with less than 10 % left (every other touched crate has more)

| Crate, target | accessor | S1 | stage one | stage two |
| --- | --- | --- | --- | --- |
| `editor-commands` lib-test, bytes | 1,039 | 686 | 686 | 686 |
| `editor-commands` lib, bytes | 7,455 | 7,102 | 7,102 | 7,102 |
| `editor-commands-2` lib and lib-test, files | 0 | 0 | 0 | 0 |
| `raster-model` lib-test, lines | 308 | 201 | 88 (bytes 4.6 %) | 63 (bytes 4.1 %); 110 with testsplit |
| `raster-model` lib | — | bytes 8.3 % | bytes 6.0 %, 323 lines | bytes 5.5 %, 304 lines |
| `raster-editor` lib-test, bytes | — | 8.4 % | 8.4 % | 8.4 % |
| `semio-plugin-actor-host` lib-test, lines | untouched | 203 | 203 | 203 |
| `semio-plugin` lib-test, lines and bytes | untouched | 295 lines, 5.7 % bytes | same | same |

The live tree itself has 143 free lines in `semio-plugin-actor-host` lib-test; mounting the blob port there needs the two test targets.

## Stage one: what the parts code against

In the model crate (`semio-s-artifact-raster-raster-model`):

| Item | Signature |
| --- | --- |
| the value | `LayerImage`, `Intent`, `Action`, `Selection`, `Witness`, `ValueId`, `TiledImageRef`, `BlobHost`, `MaterializeError`, `PixelOperation` (re-exported from `M`) |
| door | `asset_pixels(&RasterAsset, &dyn AssetSource) -> Result<Cow<[u8]>, AssetPending>`, `asset_extent`, `asset_id_of` |
| tile assets | `asset_from_tiles(child_id, target, ImageReference)`, `asset_from_value(LayerImage)`, `asset_value(&RasterAsset) -> Option<LayerImage>`, `asset_tiles(&RasterAsset) -> Option<Arc<RasterTileAsset>>`, `RasterTileAsset::{value, image, arrive}` |
| the fold | `asset_edit(&RasterAsset, Intent, Option<Witness>) -> Result<RasterAsset, ValueError>` (pure) |
| names | `value_key(&LayerImage)` = `image-<16 hex>`, `value_child_id` = `raster-value-<64 hex>` |
| roots | `value_references(&LayerImage, &mut Vec<ImageReference>)`, `snapshot_image_references(&RasterSnapshot)`, `image_reference`, `tiled_image` |
| wire | `RasterWitness { input, result, from_blank }`, `RasterWitness::{of, witness}`; schema leaves in `X/🧬️schema/🧱️tile-value` |
| stored form | `asset_tile_line(&RasterAsset) -> Option<String>`, `set_asset_tiles`; native record field `tiles`, SQLite column `raster_asset.tiles` |

The `assets` map keeps its type, so nothing breaks until a part changes a producer. `repo cargo … update --workspace --offline` must confirm the hand-written lock entry of `semio-framework-pixels-materialize`.

## Conditions of the switch (none may be left for later)

- **C1, SQLite keeps the root.** Written in stage one with tests; it must compile and pass.
- **C2, unsettled values are stored.** Written in stage two; it must compile and pass. Stored form: `LayerImage::to_bytes` / `from_bytes` (`M/📼️stored`), a table of entries in dependency order, shared inputs and originals once, total (no refusal, no recursion). A snapshot holds `unsettled:<base64>` in the same `tiles` field and column, so record, paged, SQLite and TypeScript codecs carry it. Reading replays `LayerImage::edit`; a damaged form is `raster.asset.stored-invalid` (EN, DE). Open: the paged receiver accounts only the asset owner, not the decoded nodes; a very large value may exceed a text limit of the record parser (check with a 131,072-point stroke).
- **C3, the archive takes the roots along.** `LocalDocumentArchive.references` is one line of at most 8,192 bytes and is dropped silently when longer. It has to be a list of lines, and the framework needs a door for `snapshot_image_references`. Outside raster.
- **C4, blobs before the line.** A command emits an edit only after its blobs are written.

## Rules for every part

- Own only the files listed. Registries, `Cargo.toml`, `Cargo.lock`, `📋️build-owners.json`: ask part D's owner.
- Keep: behaviour of a document with inline pixels; the accessor law (`X/🧬️schema/🧪️tests/🚪️asset-door`; adjust its carrier counts when you remove a carrier, never add a reader to them); EN and DE for every new refusal; the wire ordinals of existing commands (new rows go at the end); limits of 262,144 bytes, 32 files, 4,000 lines.
- Tight already. Model: the **library** has 304 free lines, its test target 110 after the split (63 before). No new test goes into the model: paged laws go to model-tests through `ArtifactStoreSnapshot::admit_paged_snapshot`, the rest to the companion. The inline tests left in the model need private parts (structural wire, value cursor, text codec); moving them would raise the test target to 304 at most. Beyond that the model library itself has to be split: put new types of the parts into new crates. `editor-commands`: 686 free bytes, so a new command goes into its own crate, like `🎮️commands/🫙️image-tile-commands`. `editor-commands-2`: 0 free files.
- Every change: a language-neutral fixture, a Rust law, a TypeScript check against a third-party library.

## Part A: mutations and diff

**Files.** `X/🧬️schema/{🔺️diff,🧬️mutations}`, `X/🚪️io/{📝️text,💾️binary}/{🔺️diff,🧬️mutations}`.
**Do.** Pixel mutations carry intent fields plus `witness: RasterWitness` instead of bytes; `AddLayerAsset { asset_id, image: <reference line>, child_id }`; the fold calls `asset_edit`; `repaint-canvas` and `kernel-job` go; a `set-layer-image` inverse; `references()` on every leaf.
**Signatures.** `fn intent(&self) -> Intent` per pixel leaf; `fn references(&self) -> Vec<protocol::ImageReference>` from the table in `notes-asset-accessor-2026-12-23.md` (result, stored inputs, mask selection, `split.original`, blank root when `from_blank`).
**Tests.** For each mutation: apply on a tile asset gives the witnessed result; a moved input gives an unsettled value; inverse restores the earlier value; `references()` equals the fixture list; `line()` of it is under 8,192 bytes.
**Must not change.** Mutation names, wire tags and leaf descriptors of existing kinds; the stroke-history law.

## Part B: host, session, store preparation

**Files.** `H/**`, `X/✏️editor/{🧠️session,📬️store-preparation}`.
**Do.** A resident tile store that implements `AssetSource` and `BlobHost`; one driver over `M`'s `Materializer` replaces pixel source, compute, result, publication and image copy; snapshot clone and census count the tile asset.
**Signatures.** `struct ResidentTiles; impl AssetSource for ResidentTiles; impl BlobHost for ResidentTiles`; `fn settle(asset: &RasterAsset, host: &mut dyn BlobHost, units: usize) -> Result<Status, MaterializeError>` ending in `RasterTileAsset::arrive`.
**Tests.** Two edits of one input settle to the same pixels in both orders of arrival; cancel at every step releases everything (existing frontier laws); delete one blob and see pending, restore it and see done; memory ceiling of the driver.
**Must not change.** Grant accounting and retirement laws of the host; no computation inside a fold.

## Part C: io readers and writers

**Files.** `X/🚪️io/**` except `📸️snapshot` codecs and `{📝️text,💾️binary}/{🔺️diff,🧬️mutations}`: composite, scene projection, asset and kind, media bridge, semio bridge, format bridges, export, import.
**Do.** Every read passes an `AssetSource`; compositor reads whole images from tiles up to 16.7 MP; scene projection publishes a **pending entry** (digest, width, height, no content) for an image not here (see the contradiction below).
**Signatures.** `raster_composite_image(&RasterSnapshot, &dyn AssetSource)`, `assets_json_from_document(&RasterSnapshot, &dyn AssetSource)`, `raster_asset(assets, id, &dyn AssetSource)`.
**Tests.** Composite of a tile document equals the inline one byte for byte (`sharp`); a pending image keeps its entry; export refuses with the pending notice.
**Must not change.** Composite pixels, export bytes, the `assetsJson` shape that raster-colour publishes (their files).

## Part D: editor, viewer, manifests

**Files.** The rest of `X/✏️editor`, `X/👁️viewer`, `X/🧬️schema/📢️fault-notices`, raster `Cargo.toml`, lock, `📋️build-owners.json`.
**Do.** Commands write tiles through the blob port, then emit refs with witnesses; pending UI (inspector row exists; hatched layer, progress, cancel); budget for tile documents; import, paste, text and shape author refs.
**Signatures.** `fn store_image(rgba, width, height) -> (job, TiledImageRef)` in a new crate, used by every producer.
**Tests.** A gesture emits nothing before its blobs are written; cancel mid-write emits nothing; two users paint one layer and both strokes stay; open a tile document, see pending, then pixels; EN and DE.
**Must not change.** Command ids and ordinals, inline behaviour until part A lands, colour's publication files.

**Order.** A, B and C can be written side by side against stage one. D needs the payload types of A. All four land together.

## Where the publication design and this plan disagree

`design-image-content-publication-2026-12-23.md` (raster-colour). Their files stay theirs; these are for them to decide.

| Design | Plan / stage one | Contradiction |
| --- | --- | --- |
| lines 13 and 18: `digest` is the content hash of the pixels and the image identity | stage one: a value is `raster-value-<value id>` (`X/🧬️schema/🧱️tile-value`, `value_child_id`); an unsettled value has no pixel hash until computed | Same pixels can get two digests, and a digest cannot be given before the pixels exist. The identity should be "the child id", which today is the pixel hash and later the value id |
| line 19: later "an entry lists tiles, each with its own digest and content" | `🧱️tiles/🧬️schema/🦀️.rs:27-31` `Entry::{Empty, Uniform, Blob}`; `🧱️tiles/🌳️tree/🦀️.rs:149-151` | Blank and one-colour tiles have no blob and no hash. The list needs a form without digest and content |
| line 19 (`digest` per tile) and lines 16-17 (content is base64 PNG) | plan section 4: tile blobs are raw, optionally wrapped, bytes in the blob store, addressed by BLAKE3 of the blob | Two encodings and two hashes of one tile. A tile digest should be the `TileHash`; whether the content is the blob or a PNG has to be chosen once |
| lines 35-36: a record without `data` is "not here yet" | accessor patch: such a record now carries `"pending": true` | Resolved. Colour's live `projected_images` still leaves it out; part C (or colour) has to keep the entry |
| line 35: keep showing the previous image | plan line 86: last picture dimmed and hatched, with a label and progress | Two different pending looks. Choose one for both hosts |

Lines 45-52 agree with the plan: only tiles stop whole photos travelling after a stroke, and the inline surface cannot carry a document near the 60 MiB budget.
