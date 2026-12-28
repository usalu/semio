# Picture transfer end to end: plan (prepared only)

2026-12-23, about 01:00. Read from source; nothing compiled, typechecked or run. Builds on `🖼️large-content.md` (decision stays: the framework image
references and tile trees, no second store). Line numbers drift.

`F` = `🧰️framework/🔨️modules`, `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `W` = `M/🏪️store/👷️worker`, `H` = `🌎️hub/🏗️bootstrap/🔌️document-socket`,
`CAS` = `🌎️hub/🗿️artifact-authority/🧱️chunk-cas`, `E` = `M/📺️renderer/🧑‍🎨engine/🧱️elements`,
`D` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any`, `ST` = `D/../🧱️structure/🧬️schema/🧬️mutations`,
`R` = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END`.
**[g1]** = read on g1-m18 (read-only `listing`/`read`), newer than or absent from this checkout.

## Seventh pass (2026-12-23): the blob transfer is built by the raster worker (supersedes every transfer part below)

**Failures first:** `M/🏪️store/🔄️sync/🫧️blob-transfer/🦀️.rs` was draw's file at the worker's path; it is moved, theirs had not arrived here. The crate
draw prepared beside it is still listed in both workspace manifests and has no source of its own: remove `📦️packages` and the two member lines together.

- Theirs (read in this tree and on g1-server, g1-m18): upload gate, fetch, retry on `sync.blob-missing`, guest load miss, progress and cancel, in
  `W/🫧️blob-transfer` (+ `🙋️want`, `🚚️document`), `W/📁️folder/🫧️images`, `M/🏪️store/🔄️sync/🫧️blob-transfer`, `🖥️native/🎭️actor/🫧️actor-blobs`,
  wgpu `🐚️plugin-bridge/🫙️guest-blobs`; codec `📡️wire/🫧️blob`. Images only.
- Retired to `🫧️own-blob-transfer/` and `🗃️own-collisions/`: lists `blob-browser-transfer`, `native-blob-transfer`, `guest-blob-demand`,
  `guest-blob-demand-page`; `W/🫧️blob-lane`, `W/🫧️blob-demand`, `E/🏛️ShellHost/🫧️content-demand`, the native crate's sources and actor module.
- `blob-reference-type` now keeps their names (`ImageReference::{line,parse}`, `image_references()`, `parseImageReferenceLine(s)`), which answer the
  images of a line. `shipped-roots` is redone on their `serveBlobWants`.
- Left: byte files in their engines (blocks `picture-asset` and font files), hub limits and visibility (`blob-hub-checks`), picture producers and
  readers, references of snapshots and archives. Questions to them: `R/note-from-draw-blob-open-points-2026-12-23.md`.

## Sixth pass (2026-12-23): decoder into tiles, asset record (prepared only)

**Failures first:** draw's asset change is **not complete** (`picture-asset`, `complete: false`, do not apply; its `open` names what is missing).
No Rust compiled; no repo test or typecheck.

- `picture-asset` (14): record `{width, height, root, byteSize, mediaType}` in the schema files, leaf invariant and `references()`, validation;
  `drawing_image_samples` removed. Old-form text only in the TypeScript parser.
- `PictureTilesJob` (`🔲️pixels/🧱️tiles/🌊️rows/🖼️picture`, both languages; mounted by `picture-rows` 58, 59, changes `Cargo.lock`): rows for baseline
  PNG/JPEG up to 67,108,864 pixels, whole up to 16,777,216 for progressive, multi-scan and interlaced. Rust test covers headers only.
- `PictureAdmissionJob` now derives the cap from the file and names the reason in English and German.
- The JPEG test's `Ajv2020` is an alias of the draft-07 class from `ajv`: no fault in the tree, it passes unmodified under vitest.

## Fifth pass (2026-12-23): row-wise decoding (prepared only)

**Failures and open first:** no Rust is compiled; no repo test or typecheck ran. **Draw's asset (step 3) was not started.** No decode or draw limit was raised.

List `picture-rows` (mounted in `check-all-plans.py`; no find misses). `F` = `🧰️framework/🔨️modules`.

| What | Where | State |
|---|---|---|
| JPEG by MCU rows: `banded()`, `band()`, `resume()` | `F/🔲️pixels/📸️jpeg/📥️decode` (both languages, list) | one row of blocks held; combines with `reduce(8)` for a preview pass |
| PNG by rows | TypeScript: same three calls (list). Rust: `PngScanlineDecoder` as it is | one row and the previous one held |
| rows to tiles, upright while decoding, preview | new `RowEncodeJob`: `F/🔲️pixels/🧱️tiles/🌊️rows/🦀️.rs` (new file), TypeScript in `🧱️tiles/🟦️.ts` (list) | one band of 128 stored rows, each tile filed once |

Bounds: progressive JPEG, a JPEG with more than one scan and interlaced PNG are refused in row mode; they need the whole picture, so keep today's
16,777,216 pixel cap for them. Row mode is still under the decoders' 67,108,864 pixels (100 megapixels needs `MAXIMUM_JPEG_PIXELS` and both PNG input
bounds raised) and tiles under 16,384 a side. Both decoders hold the encoded file (64 MiB). The Rust scanline decoder has no funded or paged form.
The preview of a PNG fills from the stored top while rows arrive; a JPEG can show a whole 1/8 preview first by a first reduced pass.

Checked: TypeScript with the list applied to a scratch mirror under Node 24 (`bun:test` shimmed): 25 new tests pass (oracles `sharp`,
`@noble/hashes`), `tsc --strict` on the three new tests is clean. The existing JPEG tests pass there with their schema check stubbed: it compiles a
draft-07 schema with `Ajv2020`, which throws under Node here, independent of this list. New Rust tests: `🧱️tiles/🌊️rows/🧪️tests`,
`📸️jpeg/📥️decode/🧪️tests/🎞️bands`, `📷️png/📥️decode/🧪️tests/🎞️bands` (mounted by the list).

Not written: the job that runs a decoder into `RowEncodeJob` (it belongs to the per-client cache of step 3: orientation from
`encoded_orientation`, progressive or interlaced falls back to the whole decode).

## Fourth pass (2026-12-23): draw's asset, producer core only

**Draw's asset is not changed.** `DrawingImageAsset` still holds `samples`; no import, reader, fixture or example was touched. Saved files with blobs and
collection are not written.

Prepared, new and unmounted: `D/🧬️schema/🖼️picture-original/` (`🔣️.json` record `{width, height, root, byteSize, mediaType}`, flat because draw has no
pixel editing; `🟦️.ts`, `🦀️.rs`, tests, fixtures from `sharp` and `@noble/hashes`). It probes PNG and JPEG headers, answers the upright extent, checks
size, pixel, document and upload limits before anything is written, addresses the chunks one per step, and carries the EN/DE texts, the old-form one
included. List `picture-original` (3) mounts it. It takes bytes whose metadata is already removed (`picture-metadata` goes first).
The TS test passes under Node 24 with `bun:test` shimmed to `node:test`; no repo test ran; Rust is not compiled.

- Producers must pass the readers' decode cap (16,777,216, `EncodedDecodeLimits::MAXIMUM`) as `decodablePixels`: the 100 MP limit alone would admit
  pictures nobody can show.
- **No decoder delivers bands.** `ImageDecodeJob` answers one whole raster, for PNG and JPEG alike; band-wise tiles and a preview need row-wise PNG and
  MCU-row-wise baseline JPEG decoding first.
- The producer charges file plus root blob against 64 MiB; the hub compares the file alone, so the producer is stricter by at most 32 KiB.

Left for the persisted change (one batch, after `list-operations`, before artboards; it must supersede X4.3 and X5.2 of `orientation` in a list named
`after` it): record in `🔣️.json`, `🟦️.ts`, `🦀️.rs`, `🛰️.proto`, `🔗️.graphql`, snapshot, diff, validation, sqlite; `references()` on the
`import-image-asset` leaf; the old-form refusal at open; every producer (step 3 of S4 below) on this job; a decode cache and its readers (scene, export,
trace, crop, clipboard) with placeholder; the 19 JSON and 44 test files listed under "Fixtures and test code with inline pixels".

## Third pass (2026-12-23, later): native transfer and the page side of the load miss

Prepared only; nothing compiled, typechecked or run.

| Step | State | Files |
|---|---|---|
| native upload and fetch | prepared | new crate `M/🏪️store/🔄️sync/🫧️blob-transfer` (turn based, tests `🧪️tests/🔬️unit/🦀️.rs` on the fixture of the TypeScript twin), new `🖥️native/🎭️actor/🫧️actor-blob-transfers`, list `native-blob-transfer` (14) |
| page side of the guest load miss | prepared | new `W/🫧️blob-demand`, `E/🏛️ShellHost/🫧️content-demand` (+ test), list `guest-blob-demand` (10); list `guest-blob-demand-page` (7) for the two files that exist on g1-m18 only, **not registered** in the check |
| draw's asset with limit check, saved files, collection | **not written** | design of the asset change below |

Before `native-blob-transfer` works:
- it calls `semio_framework_blob_folder::guest_staging`, part of the raster worker's native folder binding (g1-m18 only today);
- that binding's `admit_authored_images` refuses every picture edit of a shared space (`local.blob-unsupported`): its `if self.hub_space_id.is_some()` branch has to go, or nothing is uploaded;
- its `Cargo.toml` already names `blob-folder`, so edit 3 is dropped there.

Open natively: a guest load that misses is answered at once (no retry when the fetch arrives), no progress event reaches the shell, references named only by a bootstrap pack or snapshot are not fetched. `Cargo.lock` changes (new member).

## Draw's asset (step 3, design only)

- Record, schema first (`🔣️.json`, `🟦️.ts`, `🦀️.rs`, `🛰️.proto`, `🔗️.graphql`, sqlite):
  `{width, height, mediaType, original: {root, byteSize} | null, tiles: {root} | null}`, exactly one of `original` (imported, upright extent) and `tiles`
  (pixels edited in the app). `samples` goes.
- The leaf declares `references()`: `BlobReference::Bytes` for `original`, `BlobReference::Image` for `tiles`. Its invariant checks extent and addresses.
- Producer order, **all before the edit**: `MetadataRemovalJob` on the picked bytes → upright extent (`🖼️image/🧭️orientation`) → `ByteTreeJob` over the
  clean bytes (addresses only) → `blob_limit_refusal(limits, originals the document already names with their sizes, unconfirmed bytes, [(Bytes, size)])`
  and the pixel limit on `width × height` (the reference line of a file has no extent, so this check is the producer's) → on refusal show
  `refusal.notice()` and write nothing → `blob-write` every chunk and the root, await every receipt → emit the mutation. Cancel before the last step
  leaves unnamed blobs only.
- Readers take decoded tiles from a per-client cache keyed by the original's root, filled band by band, preview first; while empty the layer is a
  rectangle of its size with "Picture is loading" / "Bild wird geladen", after a fault "Picture unavailable" / "Bild nicht verfügbar".
- An old drawing with `samples` is refused on open with "This drawing stores pictures in an old form and cannot be opened. Import the pictures into a new
  drawing again." / "Diese Zeichnung speichert Bilder in einer alten Form und kann nicht geöffnet werden. Importieren Sie die Bilder erneut in eine neue
  Zeichnung." No compatibility reader.
- Fixtures and tests to rewrite by hand: the lists under "Fixtures and test code with inline pixels".

## Decisions and state (2026-12-23, second pass; supersede the sections below where they differ)

**Failures and open first**

1. Nothing is compiled, typechecked or run as a test (Rust and the TS of this pass).
2. **A 24 MP photo stored as a tile tree is refused today.** The hub stores tiles raw (96 MB), over the 64 MiB per blob. See "Size on the hub".
3. **No producer checks a limit before the edit** (draw's import does not call `blob_limit_refusal`); only the hub refuses.
4. **"Visible first" is only the mechanism:** urgent transfers take the next free slot (`showHubReferences`, `demandHubBlob`), but no view calls them.
   The page half of the guest load miss is `guest-blob-effect.ts`, which exists on g1-m18 only; no edit for it is prepared.
5. Not written: compressed storage or original-file storage, row-wise decoders for 100 MP, native upload and fetch, draw's asset, saved files, collection.
6. The hub cannot check the pixel count of a picture kept as a file (the line has its length only): producer and decoders must.
7. An admission whose commit fails after the log already took the edit is counted only after the next restart.

**Decisions**

- 64 MiB per referenced thing counts **bytes stored and sent**; the 1 GiB per document and the 256 MiB unconfirmed are read the same way (my reading).
  A separate limit of **100 megapixels** (`picturePixels`, `OS_HUB_PICTURE_PIXEL_LIMIT`, code `sync.picture-too-large`, EN/DE); the tile bound goes from
  67,108,864 to 100,000,000 pixels (edits 25 to 27 of `blob-reference-type`).
- 8 blocks of 64 KiB in flight per client, urgent (visible) first.
- A blob is visible to a document whose log names it, or to its uploader.
- **Check and ledger entry are one step:** `BlobLedger::admit` checks and enters under one lock and returns a `BlobAdmission` that counts until it is
  committed (after the log has the batch) or dropped. Assumes one hub process owns a document's log.
- **The ledger is rebuilt from the logs**, not persisted: it is a projection, so there is no second truth. A restart loses unconfirmed uploads and
  admissions; the client's batch is then refused as missing and uploaded and sent again.

**Size on the hub, 24 MP (6000×4000)**

Measured on two macOS wallpapers scaled or cropped to size (not camera files; "noise" adds sensor-like noise). Deflate numbers are zlib over 128 px tiles
with fixed Huffman as a stand-in for our encoder (fixed Huffman, shorter match search, so likely no smaller), every fourth block of tiles sampled.

| Form | Stored MB |
|---|---|
| raw tiles (today) | 96 (+ nodes) |
| deflated tiles, our kind of encoder | 28 to 59 |
| deflated tiles, dynamic Huffman (we have none) | 23 to 48 |
| PNG original | 25 to 30 |
| JPEG original, quality 90 | 3.3 to 7.4 |

**Original file plus locally derived tiles is better for size**, by about 4 to 18 times against deflated tiles for a JPEG. At 100 MP deflated tiles would
be 120 to 250 MB and never fit 64 MiB; the JPEG original stays near 15 to 30 MB. Recommended:

- an imported picture is its original file: draw asset `{width, height, original: {root, byteSize}}` (byte reference, chunks of 64 KiB);
- each client derives tiles locally, tile by tile, rebuildable and never uploaded; needs row-wise PNG and MCU-row-wise baseline JPEG decoding
  (progressive JPEG and interlaced PNG need the whole picture: refuse them above what memory allows);
- tile trees go to the hub only for pixels edited in the app (raster), and those are stored deflated: the CAS object becomes `encoding byte + payload`,
  the address stays that of the raw bytes, the ledger charges the stored length;
- cost: a reader sees nothing of a picture until its file is there (a few MB), then tiles appear one by one.

This replaces S4 below (tile tree in draw's asset).

**Where bytes are checked against their address when they arrive**

- Hub blob store: `🌎️hub/🗿️artifact-authority/🧱️chunk-cas/🫧️tile-blob/🦀️.rs:156` (`put`, existing), for every blob, a file's root blob included.
- Before it, on the socket: `🔲️pixels/🧱️tiles/🗜️wrapper/🦀️.rs:32` (`unwrap_blob`, existing).
- That a root blob is the root of *this* reference and lists the right number of chunks: `F/📡️replication/🎮️mutation/🗃️byte-reference/🦀️.rs`,
  `ByteReference::chunks` (prepared), called by the hub's `closure` at admission.

**Steps**

| Step | State | Edit list / files |
|---|---|---|
| 1 type, codec, limits | prepared, new decisions in | `blob-reference-type` (27) |
| 2 hub checks | prepared, one-step admission, small edits | `blob-hub-checks` (ledger in `📒️blob-ledger`) |
| 3 browser upload and fetch | prepared | `blob-browser-transfer` (11), `W/🫧️blob-transfer`, `W/🫧️blob-lane` |
| tests: hub socket, worker lane | written, not run | `H/🫧️blob/🧪️tests/🔬️unit/🦀️.rs` (mounted by the hub list; new dev-dependency on the route testkit, lock file changes), `W/🫧️blob-lane/🧪️tests/🟦️.ts` |
| fetch on a guest load miss | worker half only | `demandHubBlob` in `W/🫧️blob-lane` |
| native upload and fetch; draw's asset with limit check; saved files; collection | **not written** | |

The raster worker's `H/🫧️blob/🦀️.rs` is unchanged since it was read (same SHA-256 here and on g1-m18, 8,401 bytes); its whole-file replacement is now
nine small edits (`3.1` to `3.9`).

### Fixtures and test code with inline pixels (step 5, by hand; found by shape, so candidates)

Paths are below `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/` unless written in full.

#### JSON (19)
- `🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-image/🧪️tests/🧫️fixtures/🔣️.json`
- `🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-pdf/🖼️pictures/🧫️fixtures/🔣️.json`
- `🪆️subsets/✳️any/✏️editor/🎮️commands/🩹️patch-layer/🧪️tests/🧫️fixtures/🔣️.json`
- `🪆️subsets/✳️any/✏️editor/📋️clipboard/🧪️tests/🧫️fixtures/🔣️.json`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🌉️args-bridge/🔣️host-actions.json`
- `🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/🧪️tests/🧫️fixtures/🔣️.json`
- `🪆️subsets/✳️any/🚪️io/🖼️image/🧪️tests/🧫️fixtures/🔣️.json`
- `🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures/🧾️recorded-bytes/🖼️images.json`
- `🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json`
- `🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/⚠️invalid/🔣️.json`
- `🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🎬️vector/🔣️.json`
- `🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔍️scale/🔣️.json`
- `🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json`
- `🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🎬️scene/🔍️trace/🔣️.json`
- `🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧾️all-fields/🔣️.json`
- `🪆️subsets/✳️any/🧬️schema/✅️validation/🧪️.json`
- `🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/📥️import-image-asset/➕️adds/📸️snapshot/➡️after/🔣️.json`
- `🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/📥️import-image-asset/➕️adds/🔺️diff/🔣️.json`
- `🪆️subsets/🧱️structure/🧪️tests/🧫️fixtures/🧬️mutations/📥️import-image-asset/➕️adds/🦠️mutation/🔣️.json`
#### test code (44)
- `🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-image/🧪️tests/🔬️orientation/🟦️.ts`
- `🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-image/🧱️place/🧪️tests/🔬️unit/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-image/🧵️publication/🧪️tests/🟦️.ts`
- `🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-pdf/🖼️pictures/🧪️tests/🔬️unit/🟦️.ts`
- `🪆️subsets/✳️any/✏️editor/🎮️commands/📥️import-pdf/🖼️pictures/🧪️tests/🔬️unit/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/📋️clipboard/🧪️tests/🔬️unit/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🔀️rebase/🖼️images/🧪️tests/🔬️unit/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🔀️rebase/🧪️tests/🔬️unit/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️canvas-tool/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️crop-canvas/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️gesture-operation-owner/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️snapping/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit-2/✉️envelope-laws/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit-2/👆️pointer-laws/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit-2/🔷️node-laws/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/✋️gesture-laws/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🎛️selection-laws/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/👯️two-editor-laws/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️rerun-laws/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🖼️canvas-laws/🦀️.rs`
- `🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧰️utility-laws/🦀️.rs`
- `🪆️subsets/✳️any/🚪️io/💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs`
- `🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs`
- `🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🧵️write/🧪️tests/🟦️.ts`
- `🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🧪️tests/🦀️.rs`
- `🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🔬️unit/🟦️.ts`
- `🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🔬️unit/🦀️.rs`
- `🪆️subsets/✳️any/🚪️io/🖼️image/🧪️tests/🟦️.ts`
- `🪆️subsets/✳️any/🚪️io/🧪️tests/🔬️unit/🦀️.rs`
- `🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts`
- `🪆️subsets/✳️any/🧬️schema/🎬️scene/📋️prepare/🧪️tests/📦paged-samples/🦀️.rs`
- `🪆️subsets/✳️any/🧬️schema/🎬️scene/📷️raster/🧪️tests/🔬️unit/🦀️.rs`
- `🪆️subsets/✳️any/🧬️schema/🎬️scene/🔍️trace/🧪️tests/🔬️unit/🟦️.ts`
- `🪆️subsets/✳️any/🧬️schema/🎬️scene/🖼️asset/🧪️tests/🦀️.rs`
- `🪆️subsets/✳️any/🧬️schema/🔺️diff/🧪️tests/🏋️copy-bench/🦀️.rs`
- `🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️asset-replay/🟦️.ts`
- `🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️asset-replay/🦀️.rs`
- `🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs`
- `🪆️subsets/✳️any/🧬️schema/🧵️vector/🧪️tests.ts`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🔨️modules/🏠️host/🧰️owned/📐️footprint/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🔨️modules/🏠️host/🧰️owned/🧪️tests/📋️native-owner/🟦️.ts`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️retained-mutation-authority/🧬️snapshot-laws/🦀️.rs`
- `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🔨️modules/🏠️host/🧰️owned/🧪️tests/🔬️retained-mutation-authority/🧰️kit/🦀️.rs`

## Findings the plan started from

1. **A picture above roughly 161×161 to 209×209 px still cannot reach anybody** (one row ≤ 262,144 bytes, 6 to 10 bytes a pixel; `🖼️large-content-proof.md`, unrun).
   Agent aae0e2f3a9f80a185 (`🚚️large-edits.md`, `🧾️hub-atomic-groups.md`; not re-read here): inverses never travel; the prepared refusal (`limits`) stops
   one forward operation above 252 KiB, or all above 960 KiB (512 bytes each on top), and puts the inline limit at about 65,000 pixels, above the
   estimate in 1. An 8 MiB batch (`wide`) is proposed, unverified; it does not replace references.
2. **No client uploads or fetches a blob.** Native actor: `ServerFrame::Blob(_) => {}` (`M/🏪️store/🔄️sync/🖥️native/🎭️actor/📨️actor-hub-frames-acks-and-delivery/🦀️.rs:128`);
   browser: no caller. [g1] the raster worker confirms it (`R/notes-folder-blobs-phase3-2026-12-23.md`, next step 6) and **nobody is building it**: phase-3
   sessions are build, colour, geometry, content; tiles come after (`R/plan-phase3-2026-12-22.md`). Only an empty folder
   `F/📡️replication/🚪️io/💾️binary/📡️wire/🫧️blob/` existed there; the codec below fills exactly that path.
3. **The hub serves any blob of the space**, not only those the document refers to: `BlobRequest::Get` checks `may_read` and the space
   (`H/🫧️blob/🦀️.rs:94`; rights from `DocumentRead`/`DocumentWrite`, `H/🦀️.rs:533-546`). `Query` answers presence to readers too. No per-participant limit.
4. **[g1] A native shared space refuses every edit that names a picture** (`local.blob-unsupported`). Draw's schema swap before native upload would
   turn today's working small native pictures into refusals.
5. **A refused batch is withdrawn.** `sync.blob-missing` is not transient for the browser (`F/📞️directory-client/🟦️.ts:169-188` accepts only
   `hub.unavailable`) nor for the native actor; [g1] raster notes the same.
6. **Saved files are not self-contained** outside a native folder: [g1] native folder binding writes blobs to `<folder>/.semio/blobs` before the log
   (`F/📁️filesystem/🫙️blob-folder` `secure`, not yet in this checkout); browser folders and `LocalDocumentArchive` carry none.
7. **Pictures that exist only in a snapshot** (opened or imported document) are named by no envelope, so nothing uploads or admits them.
8. [g1] Guest blob pins (holder `guest:<plugin>`, `E/🔌️PluginRuntime/🛰️runtime-singletons/guest-blob-effect.ts`) are never released; a `blob-load` miss
   is answered "nowhere" instead of asking the hub.
9. No byte-file reference (originals, fonts), no scaled levels, no preview decode.
10. [g1] `F/📡️replication/🚪️io/💾️binary/🔗️causal/{🦀️.rs,🧮️backbone/🟦️.ts}` changed at 00:44 (whole-edit work): re-read before E3.

## What exists

| Part | Where | State |
|---|---|---|
| Blob frames, Rust | `F/📡️replication/📡️wire/🫧️blob/🦀️.rs`; client tag 8, server tag 13 (`…/🔌️frame-codec/🦀️.rs:45,167`) | complete |
| Blob frames, TypeScript | `F/📡️replication/🚪️io/💾️binary/📡️wire/🫧️blob/🟦️.ts` | **new, prepared by this plan, unmounted, unrun** |
| Reference line | `F/📡️replication/🎮️mutation/🖼️image-reference/{🦀️.rs,🟦️.ts}` (`<64 hex>:<w>x<h>`, ≤ 8,192 bytes); envelope field `…/🔗️causal/🦀️.rs:74`; TS codec carries it (`…/💾️binary/🔗️causal/🟦️.ts:27,159,183`) | complete; no leaf declares `references` |
| Declaration | `Mutation::references` (`F/📡️replication/🎮️mutation/🦀️.rs:64`), `MutationKind::references` (`M/📡️spr/🎮️command/🦀️.rs:279`), derive forwards it | operations only, no snapshot twin |
| Tiles | `F/🔲️pixels/🧱️tiles/{🦀️.rs,🟦️.ts}`: `EncodeJob`, `ReadJob`, `unwrapBlob`, `imageLink`, `blobLinks`; 128 px, blob ≤ 65,536, side ≤ 16,384, ≤ 67,108,864 px | both languages walk a tree |
| Browser store | `W/🧱️blob-cache/🗄️store/🟦️.ts`: `pin`, `hold`, `acknowledge`, `cache`, `get`; pinned never evicted | only guest effects use it [g1] |
| Hub | `H/🫧️blob/🦀️.rs` (query, put, get, `admit_references` :117), wired `H/🦀️.rs:318,363`; `CAS/🫧️tile-blob/🦀️.rs` (query ≤ 1,024, 4 GiB per space) | Rust written, not compiled by anyone |
| Durable outbox | `W/📮️hub-outbox` + `🗄️durable` | unacknowledged edits survive reload |
| Guest blob host [g1] | native and React shell serve `blob-load`/`blob-write` | no wasm round trip run |

Permission today: the space comes only from the socket grant, `put` needs write, `get`/`missing` need read, a batch naming an incomplete tree is refused
whole. Hash: the hub verifies on put (`unwrap_blob`); the TS store verifies on `pin` and `cache`.

## Rules

- **Upload before naming:** blobs are on the hub before the first envelope that names them is sent. Outbox order is unchanged (FIFO).
- **Resume** is content addressing: after any reconnect, `Query`, then `Put` only what is missing. Nothing about progress is persisted.
- **Atomic groups** (agreed with agent aae0e2f3a9f80a185): groups carry references only, never pixels; no byte bound is written here, theirs apply
  (`DOCUMENT_BACKBONE_BATCH_LIMITS`, `🧭️edit-lane`). An ordinary multi-operation edit travels as one `Commands` batch, not as atomic parts
  (`ATOMIC_SOCKET_PERSISTENCE_ENABLED = false`), so the gate and the retry are per batch.
- **`sync.blob-missing` is retried, never withdrawn**, and forgets what the client believed uploaded.
- **No freeze:** blob replies are handled outside the serial hub frame chain (else an upload gate waiting for an `Ack` deadlocks); at most 32 puts in
  flight per socket, so commands and presence interleave.

## Steps (each works on its own)

| Step | Content | Visible result |
|---|---|---|
| S0 (done, prepared) | TS blob frame codec, vectors, test | TS can speak the hub's frames |
| S1 | browser transfer module and outbox gate | a browser edit that names a tree arrives with its blobs (provable with a synthetic envelope) |
| S2 | browser fetch: on envelope arrival and on a guest load miss | a second browser can read the tree |
| S3 | native actor upload and fetch; remove `local.blob-unsupported` | the same for native shared spaces |
| S4 | draw schema swap to `{width,height,root}` | **imported PNG appears for the second participant** |
| S5 | placeholder, visible-first, progress, cancel, release of pins | feels immediate |
| S6 | hub: per-document fetch set and participant limits | security requirement met |
| S7 | archives and browser folders carry blobs; snapshot references | saved files are complete; opened documents share their pictures |
| S8 | byte reference `{root, byteSize}`: originals and fonts | JPEG pass-through, shared fonts |
| S9 | 24 to 50 MP, preview, scaled levels | photos |

**Smallest step after which a second participant sees an imported PNG: S1 + S2 + S4** (browser to browser over the hub). Nothing smaller exists that is
not a throwaway: any variant that keeps pixels inline stays under the 262,144-byte row. S3 must land with or before S4 if native shared spaces matter
(failure 4); recommended order S1, S2, S3, S4. S6 should land before real users share a space.

## S1: browser upload (exact edits)

1. New `W/🫧️blob-transfer/🟦️.ts` (domain neutral):
   `createBlobTransfer({ send(frame), store: Pick<BrowserBlobStore,"get"|"cache"|"pin">, progress })` →
   `receive(reply)`, `upload(roots, signal): Promise<void>`, `fetch(links, signal): Promise<void>`, `forget()`, `reset()` (socket closed: reject waiting calls).
   - `upload`: walk each root with `imageLink` + `blobLinks` over `store.get` (tiles module); `query` in slices of 1,024; `put` every missing blob
     (`encoding: "raw"`; a TS twin of Rust `wrap_blob` can add deflate later), **tiles, then nodes, then roots**; 32 in flight; resolve on all `ack`.
     A local miss rejects `missing-blob` (the outbox keeps the edit and reports it). `refused` rejects with its code; `sync.storage-full` is shown, the
     edit stays queued.
2. `W/🔌️hub-connection/🟦️.ts`, in `socket.onmessage` **before** `state.hubFrameChain = …`:
   `if (typeof messageEvent.data !== "string") { const frame = new Uint8Array(messageEvent.data); if (isServerBlobFrame(frame)) { if (state.socket === socket) state.blobs.receive(decodeBlobReplyFrame(frame).reply); return; } }`;
   send with `encodeBlobRequestFrame(request, "command")`; call `state.blobs.reset()` where the socket is dropped. Field `blobs` in `W/🧾️document-state/🟦️.ts`.
3. `W/📮️hub-outbox/🟦️.ts`, `flushMutationsToHubIfReady` (:99), after `batch.length === 0` and **before** `state.outbox.splice`:
   roots = `batch.flatMap(row => parseImageReferenceLine(row.wire.references ?? "") ?? [])` minus those in `state.uploadedRoots`;
   if any: if no upload is running, `state.blobs.upload(roots).then(add to uploadedRoots, flushMutationsToHubIfReady(state))`; `return`.
4. Same file, `queueOutbox` (:201): `store.hold("<documentId>/<mutationId>", closure)` for envelopes with references; `releaseDocumentBackboneOwnership`
   (:168): `store.acknowledge` the same holder.
5. `F/📞️directory-client/🟦️.ts:169-188` and `F/📡️replication/🚧️apply-refusal/🧬️schema/🔣️.json`: the code becomes the enum
   `["hub.unavailable","sync.blob-missing"]`; `W/🧮️hub-ack/🟦️.ts:67`: before `resendAfterTransientRefusal`, on the blob code `state.uploadedRoots.clear()`.
   Safe only together with 3 (alone it would resend for ever).
6. Export the codec from the replication TS entry.

Tests: `W/🫧️blob-transfer/🧪️tests/{🔣️.json,🟦️.ts}`: fake hub that drops the socket after k puts (second run sends only the rest), order tiles→nodes→root,
32 in flight, refusal codes; addresses against `@noble/hashes`. Add rows to `M/../🧪️tests/⏳️transient-apply-refusal` and `W/📮️hub-outbox/🧪️tests`.

## S2: browser fetch

1. `fetch` in the transfer module: `get` in slices of 64; each `data` → `unwrapBlob(encoding, bytes, hash)` (throws on a wrong hash: drop, count,
   retry once) → `store.cache`; then walk the node's links. `absent` rejects with the count. Priority queue: hashes a view waits for go first, prefetch last.
2. `W/📡️hub-frames/🟦️.ts`, `Commands` arm: after delivery (never before it, the stream must not wait) `state.blobs.fetch(links of fresh references)` in the
   background. Remote references are pinned under the document until the folder or hub state needs them no more.
3. [g1] `guest-blob-effect.ts` `answerGuestBlob`: on a `get` miss call a port `demand(hash)` that posts `{kind:"blobDemand", documentId, hash}` to the
   store worker and resolves when the blob is stored; the effect stays pending (it completes exactly once, as today), faults after the transfer gives up.
   This also serves a newcomer whose pictures arrive in the bootstrap pack and not as envelopes.

Tests: `W/🫧️blob-transfer/🧪️tests` (wrong hash never cached; visible first), `E/🔌️PluginRuntime/🧪️tests/guest-blob/🟦️.ts` (pending then answered).

## S3: native upload and fetch (Rust, not edited here)

`M/🏪️store/🔄️sync/🖥️native/🎭️actor`: route `ServerFrame::Blob` (`📨️…/🦀️.rs:128`) to a transfer state machine with the same three rules; gate
`relay_operations_to_hub` (:185) on upload of `envelope.image_references()` read from the staging or folder `BlobFolder`; `handle_ack` (:136) treats
`BLOB_MISSING_REFUSAL_CODE` like the transient refusal; remote references are fetched into `<folder>/.semio/blobs`, and a `blob-load` miss of the native
guest host asks the actor. Then delete the `local.blob-unsupported` refusal [g1]. Shared vectors with S1: the fake-hub script in `🔣️.json`, run by a Rust
twin test. Ask the raster session first: its note lists this as its next step 6.

## S4: draw asset by reference (one change; after S1 to S3)

1. Schema first: `DrawingImageAsset {width,height,root}` (`root`: 64 lower-case hex) in `D/🧬️schema/{🔣️.json,🟦️.ts:70,183-194,🛰️.proto,🔗️.graphql,🦀️.rs:447}`,
   `📸️snapshot/*`, `🔺️diff/*`, `✅️validation`, `🧬️mutations/{🦀️.rs,🟦️.ts}`, sqlite (`D/🚪️io/🪶️sqlite/📸️snapshot` drops the sample table).
2. `ST/📥️import-image-asset/🦠️mutation/🦀️.rs`: in `MutationKind` add
   `fn references(&self)->Vec<protocol::ImageReference>{…}` (hex to bytes); the invariant checks extent and root instead of `samples.len()`; inverses unchanged.
   Undo of a delete is this leaf again, so it names its picture again.
3. Import: `D/✏️editor/🎮️commands/📥️import-image/🧵️stream/🦀️.rs:217-232` (`Fill` becomes: tile one tile per turn, emit `blob-write`, await every receipt,
   then the mutation; asset id hashes width, height, root); same in `🧵️publication`, `🧱️place`, SVG import (`…/🎨️svg/…/📄️document/🦀️.rs:471`), PDF import
   (`…/📖️pdf/…/🦀️.rs:448`), clipboard (`D/✏️editor/📋️clipboard/🧵️job/🦀️.rs:400`), `D/🚪️io/🖼️image/🦀️.rs:22,131`; delete the unmounted `🖼️image/🧬️blob/`.
4. Readers: `drawing_image_samples` (`D/🧬️schema/🦀️.rs:220`) becomes a job that loads tiles (`blob-load`, `ReadJob`) and may answer pending; scene, export,
   trace, paint sampling, vector source (`D/🧬️schema/🧵️vector/🦀️.rs:24`) use it.
5. Placeholder (minimum for this step): a rectangle of the layer's size with "Picture is loading" / "Bild wird geladen" as visible and accessible text,
   in editor and viewer, redrawn on completion; "Picture unavailable" / "Bild nicht verfügbar" after a fault.
6. Handcraft every fixture with inline samples (`grep -rl samples` under `D` and `ST`).

Tests: `D/🧬️schema/🧪️tests/🖼️picture-reference/{🔣️.json,🟦️.ts,🦀️.rs}` (roots of given PNGs equal `sharp` decode + TS `EncodeJob` + `@noble/hashes`;
envelope line equals `imageReferenceLine`); two-participant journey `D/✏️editor/🧪️tests/🖼️picture-two-users`: import, peer placeholder then pixels,
delete, undo, reload, author offline after publishing.

**An existing drawing with inline pixels** no longer loads after S4: the TS guard rejects the field ("image asset has unexpected fields") and the Rust
record is expected not to decode it (unrun). Greenfield: no migration, no compatibility reader. Fixtures are rewritten by hand; development stores are recreated, pictures
re-imported. State this in the change report.

## S5: feel

Placeholder keeps size and crop; demand order = visible layers, then by screen area, then the rest; progress "n of m KB" per picture and presence text
"is adding a picture, 40 %" / "fügt ein Bild hinzu, 40 %"; cancel of an import before commit leaves only unreferenced blobs. Release: the draw job's
`guest:` pins are released after `queueOutbox` has taken its own holder (new `release(holder, hashes)` on the store).

## S6: security (hub Rust, limits also checked in the client to fail early)

- **Fetch only what the document refers to:** the hub keeps per `DocumentScope` the set of addresses reachable from the references of its admitted log and
  snapshot (rebuilt on open from the log, extended in `admit_references`). `Get` answers `Absent` for anything else; `Query` needs write.
- Keep: blob ≤ 65,536; query ≤ 1,024; get ≤ 64; space 4 GiB; picture ≤ 67,108,864 px, side ≤ 16,384; reference line ≤ 8,192 bytes.
- New, proposed: 32 puts and 64 gets in flight per socket; per participant and space 2 GiB uploaded per 24 h and 512 MiB not yet referenced; 256 MiB
  fetched per minute per socket (slow down, never drop); 4,096 pictures per document; original file ≤ 64 MiB. Codes `sync.blob-rate`,
  `sync.storage-full`, EN and DE.
- `answer` collects up to 64 blobs (4 MiB) before sending and runs in the socket's receive path: send each reply as it is read.
- Tests: `H/🫧️blob/🧪️tests/{🔣️.json,🔬️unit/🦀️.rs}`: blob of another document of the same space is `Absent`; reader cannot put or query; each limit.

## S7: offline and saved files

- **Short connection loss:** import works (tiles are local and pinned), the durable outbox holds the edit, S1 uploads on reconnect. Long offline is not a goal.
  A crash before the upload keeps pins and outbox; a browser that refuses persistence may lose both together, never one half.
- **Folders:** native done [g1]; browser folders must `PUT` the closure to the dev route (`W/🧱️blob-cache/🟦️.ts`, `?hash=`) before staging the archive.
- **Single files and archives** must contain every blob reachable from the snapshot and from the retained history (undo): a blob section
  `(hash, bytes)` in the archive, written by walking the references, verified on open, then pinned. Needs `references()` on snapshots, declared by the schema
  (`assets.*.root`), used also for upload of opened documents (failure 7), hub admission of snapshots and the S6 set.
- **Collection:** roots = references of all retained forwards and inverses on every line, of every snapshot and checkpoint, outbox, unsaved archive,
  clipboard, live views. This work deletes nothing on hub or folder; the browser evicts only unpinned cache.

## S8: byte reference `{root, byteSize}` (also for fonts, agent aa3cfb07400378c9a)

Same transport, one new entry kind. Root blob: `"SMBF"`, version 1, `byteSize` u64 LE, then the BLAKE3 of each 65,536-byte chunk (last one shorter);
one level, so ≤ 2,047 chunks = 128 MiB. Line entry `<64 hex>:<n>b` beside `<hex>:<w>x<h>`. Changes: `ImageReference` becomes an entry with two
kinds in both languages (rename to `BlobReference`), walker beside `blob_links`, hub admission, S1/S2 walkers. Vectors against `@noble/hashes`.
It replaces `F/📦️content` (stays unmounted). Draw asset gains `original: {root, byteSize} | null`. **Not written here** to avoid two authors: one of
raster and fonts must own it.

## S9: photos of 24 to 50 MP

Today refused (draw limit 16,777,216; `ImageDecodeJob` and `MAX_IMAGE_PIXELS` stay at 16 Mi while PNG and JPEG decoders admit 64 Mpx).
Way: decode into `PagedRaster`, then `TileWriter::blank` one tile per turn through the EXIF orientation (whole raster 200 MB at 50 MP, within the
512 MiB guest, to be measured); raise the three limits to 67,108,864 and side 16,384; keep the file as `original` (S8) and derive tiles and preview from
it. Preview first: JPEG DC-only 1/8 decode; PNG shows tiles as written. Scaled levels `floor(log2(source px per device px))` derived locally,
rebuildable, never in the document. Raw upload of a 50 MP tree is about 200 MB: deflate on the wire before this step.

## Prepared files (unmounted, unrun)

`F/📡️replication/🚪️io/💾️binary/📡️wire/🫧️blob/🟦️.ts`, `…/🧪️tests/🟦️.ts`, `…/🧪️tests/🧫️fixtures/🔣️.json`
(`bun test` on the test file; oracles `protobufjs/minimal` and `@noble/hashes`). Not exported from any package entry.

## Picture metadata: where picked bytes are written before anything cleans them (read 2026-12-23, nothing run)

Paths under `🧰️framework/🛍️products/💻️os/🔨️modules`.

**Stored uncleaned today (two places):**
- Agent audit lane: `🌉️mcp/🔀️dispatch/🦀️.rs:287-308` writes `redact_input(raw_input)` for every outcome, refused ones included (:436), and
  `📒️audit/🦀️.rs:105-121` redacts by key name only, so a data URL is appended whole to `~/.semio/agent/audit/agent-audit.jsonl` (:189-205). Fix: list `picture-audit`.
- wgpu tutorial recording: import chunks are dispatched as actions (`📺️renderer/…/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs:60-68`,
  `…/🖐️pointer/🎨️theme-file-import-and-accessibility/🦀️.rs:13-15`), `dispatch_action` records their arguments (`…/🎬️shell-actions/🎯️dispatch-action/🦀️.rs:117-119`,
  `…/🫧️surfaces/🎓️tutorial-runtime/🦀️.rs:181-198`) and the recording is saved as `<id>.tutorial.json` (`…/🪝️window-actions/🎓️tutorial-runtime/🦀️.rs:149-151`).
  Only while a recording runs. Fix: list `picture-shell-readers` (cleaned where the shell reads the file).

**Not stored or relayed:** command log rows carry no arguments (`🔌️plugin/📜️declaration/🎮️command/🦀️.rs:161-190`, memory only); the event log, undo, outbox,
hub and `BroadcastChannel` carry mutations, whose image asset is decoded samples (`🏪️store/👷️worker/♻️artifact-lifecycle/🟦️.ts:143,158`); React picks, drops and
pastes dispatch straight to the program (`🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts:181-204`), so its tutorial tap
(`🖱️shell-actions/🧭️input-funnel/🟦️.ts:244`) sees only the paste token; the wgpu chrome ledger keeps a bounded prefix in memory when runtime diagnostics
are on. A React action that carried a payload through `onAction` would be recorded; no user interface path does.

## Cut: motion video and HDR secondary images

The cleaner keeps the one picture a drawing shows. A motion photo's video and an HDR gain map are dropped without a notice.

## Colour profiles (plan only, nothing written)

Today samples are taken as sRGB, so a Display P3 or Adobe RGB picture shows less saturated than at its source.

- New module `🖼️image/🎨️profile` (TS and Rust, one fixture; oracle `sharp`/lcms `toColourspace("srgb")`, tolerance ±2 per channel).
- Source of the profile: JPEG `APP2 ICC_PROFILE` segments joined in order, PNG `iCCP` (inflate), WebP `ICCP`, GIF `ICCRGBG1012`. PNG precedence:
  `cICP`, `iCCP`, `sRGB`, then `gAMA` with `cHRM`. The cleaner already keeps all of these.
- Matrix profiles (Display P3, Adobe RGB, ProPhoto): read `rXYZ gXYZ bXYZ` and `rTRC gTRC bTRC` (`curv`, `para`); per channel a 256 entry table to linear,
  one 3×3 matrix (profile to XYZ D50 to linear sRGB), a table back to the sRGB curve, clipped; alpha untouched. `gAMA` alone replaces the three curves and
  `cHRM` the matrix.
- Where: the same bounded turns that apply the orientation, before samples are hashed or tiled. The stored original keeps its profile, so export of the
  original is unchanged; only derived pixels are sRGB.
- LUT profiles (`mft1`, `mft2`, `mAB `, Lab connection space, CMYK, device link) would need: multi-dimensional table lookup with tetrahedral interpolation,
  the A, M and B curve stages, Lab to XYZ, the choice of rendering intent, and four component JPEG decoding (today refused). Until then such a picture is
  decoded as sRGB.

## Agent audit narrowed (2026-12-23) — NEEDS THE USER'S DECISION

`picture-audit` changes what the agent oversight log keeps. It is not part of phase B and not in the apply order of
`check-all-plans.py`; apply after `picture-metadata` and `picture-original` (it needs `remove_image_metadata` and
`ByteTreeJob`). Checked once appended to the order: every find occurs once. Rust is not compiled or run.

- Replaced: a value that as a whole is a picture — `data:image/png;base64,` / `data:image/jpeg;base64,` with exactly that
  header and canonical base64, or a byte list — where the file is structurally complete (PNG ends at `IEND`; JPEG at
  end-of-image, followed only by further whole JPEGs) and the framework decoder decodes it.
- Record: `{"omittedPicture":{form, mediaType, byteSize, blake3, privateMetadata:"leftOut", cleanCopy:{root, byteSize}}}`.
  `blake3` is over the file bytes (with the fixed header and canonical base64 they determine the value). `cleanCopy.root`
  is the reference a drawing names after import. `input_hash` over the raw input is unchanged.
- Errors (message and details): only the quoted picture (data URL or number list) becomes a one-line note.
- Kept verbatim, however long: everything else, including a picture header followed by text (the whole string is
  recorded; no separate hash or size is added), text behind a picture's end, another or mismatching type, SVG with an
  embedded picture, GIF/WebP, pictures above the decoder limits (16,777,216 pixels, 64 MiB), JPEGs the decoder refuses or
  with non-JPEG trailers (some phones), and truncated quotes in errors. Their private metadata therefore stays in the log.
- Not prevented: a decodable picture can carry content in its pixels, in metadata parts (left out, sizes differ from
  `cleanCopy`) or in padding the decoder ignores. Hash, size and clean reference identify the value, not its content.
- Cost: one decode per picture per audit event (two events for prepare and commit). Not measured.
- Tests: fixture `📒️audit/🧫️fixtures/🔣️.json` (made with `sharp`, `@noble/hashes` and the TS metadata twin), Rust
  `🧪️tests/🕵️picture-bytes/🦀️.rs`, `🟦️.ts` (passes under Node 24 with `bun:test` shimmed).

`picture-shell-readers` H8/H9: the native picker labelled every file `application/<first accepted extension>`
(`📂️shell-doc-open` picker, `read_file_open_answer`), so draw's `source_mime` refused each natively picked PNG or JPEG.
Pictures are now labelled by content; fixture `📂️shell-doc-open/🧫️fixtures/🏷️picture-media-types/🔣️.json`.
