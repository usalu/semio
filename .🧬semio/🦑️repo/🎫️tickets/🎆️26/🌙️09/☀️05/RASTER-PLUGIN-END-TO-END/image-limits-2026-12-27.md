# 📏️ Image size limits: inventory, what is real, and the way to full-size photos (2026-12-27)

Read from `~/.l/raster/check` (and `second` for the 145 B/px comment). Nothing compiled or measured. MB = 10⁶ bytes, MiB = 2²⁰.
`IS` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs`,
`FW` = `🧰️framework`.

## 1️⃣ Limits

| Limit | Value | Where | Why it has this value | Kind |
| --- | --- | --- | --- | --- |
| Stored image bytes per document | archive ×3/8: 48 MiB (36 MiB raw); 24 MiB at a 512 MiB grant | `IS:10`, `image_bytes_budget` | share left for the history copy (measured 2.6×) | derived from the archive cap |
| Loadable archive per device | min(128 MiB, grant/8) | `IS:26,28` | "8 guest bytes per archive byte" | guess |
| Grant assumed when none arrives | 512 MiB | `IS:26` | smallest device | guess, safe side |
| Archive bytes per raw new byte | 2.6× | `IS:63` | snapshot plus history, measured | measured |
| Document archive | 128 MiB | `FW/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs:24` | edit maximum + 64 MiB | old sum of two round numbers |
| Command carrying an archive | 128 MiB + 64 KiB | `FW/🔨️modules/⏱️trace/🧮️memory/🦀️.rs:96` | what can be saved can be loaded | follows the archive |
| Saved history | 80 MiB | `FW/🔨️modules/📡️replication/⚙️codec/🎟️history-limits/🦀️.rs:18` | "ceiling of the archive", but smaller than it | stale number |
| One edit / operation | 64 MiB | `FW/🔨️modules/📡️replication/🆔️ids/🦀️.rs:38` | round number | old guess |
| One imported image in one edit | 64 MiB − 128 KiB of base64 (12 MP fits, just) | `IS:12` | edit maximum less envelope | follows the edit maximum |
| Silent fit on import | 4,194,304 px | `IS:259` | one 4 MP image fits the budget | workaround for the budget |
| Largest picture ("maximum") | 12.9 MP | `IS:15` | archive / 2.6 | follows the archive |
| Decoder pixel ceiling | 16,777,216 px | `FW/🔨️modules/🔲️pixels/🖼️image/📜️contract/🦀️.rs:4` | 4096² | chosen bound |
| Encoded file | 64 MiB | `🎞️reserved-import/🪜️base64/🦀️.rs:17` | round number | guess |
| Peak guest bytes per pixel | 145 | `IS:19` (`second`), listed in `picture-memory.json` | 93 counted buffers + 51 unexplained from one import | measured model |
| Member of a composed archive | 4 MiB | `…/📦️archive/🧬️schema/📏️member-bytes.json` | per-member reopen bound | chosen; blocks images as members |
| Contiguous reopen | 4 MiB | `…/📦️archive/🧭️reopen-route/🦀️.rs:5` | one block on wasm | allocator-motivated |
| Envelope decode (and `RASTER_MAXIMUM_NESTED_BYTES`) | 256 KiB | `FW/…/🏪️store/📦️codec/🧬️owned-schema/📄️decode-page-state-and-authority/🦀️.rs:5` | decode page budget | chosen; not on the pixel path |
| Sync: one batch | 256 KiB | `FW/🔨️modules/📡️replication/…/🧭️edit-lane/🦀️.rs:4` | wire frame | design |
| Sync: one atomic group | 8 MiB, larger is **refused** | same file `:8` | hub atomic commit | chosen |
| "Syncable image" claimed by raster | 64 MiB − 4 KiB | `IS:23` | operation maximum | **wrong**: the lane refuses above 8 MiB, so images of 8 to 64 MiB are promised sync and refused |
| Hub checkpoint | 64 MiB | `FW/🔨️modules/📡️replication/…/🏪️atomic-hub.rs:13` | round number | guess |
| Blob frame | 64 KiB (one 128² RGBA tile) | `FW/🔨️modules/📡️replication/📡️wire/🫧️blob/🦀️.rs:12` | tiled sync | design |
| Guest memory linked | 1 GiB | `FW/🔨️modules/⏱️trace/🧮️memory/🦀️.rs:19` | wasm-ld `--max-memory`; the host rewrites it | chosen; wasm32 ends at 4 GiB |
| Guest grant | default 1 GiB; ceilings desktop 2 GiB, tablet 1 GiB, phone 512 MiB | `FW/🔨️modules/⏱️trace/🧮️memory/🎚️grant` schema | device class | chosen; raster declares no `wantedBytes`, so a desktop gives it **1 GiB, not 2** |
| Contiguous request / host answer | 64 KiB / 8 MiB | `…/🧮️memory/🦀️.rs:80,92` | allocator fragmentation, seen traps | real, for single blocks |
| Browser blob cache | 512 MiB evictable | `FW/…/🏪️store/👷️worker/🧱️blob-cache/🗄️store/🟦️.ts:20` | chosen | chosen; `navigator.storage.estimate` is not used |

## 2️⃣ Real physical bounds and guesses

Real: wasm32 address space (4 GiB), what a device lets a tab grow to (phones kill long before 2 GiB), the browser's storage
quota (a share of free disk, to be asked with `storage.estimate`), and one contiguous block in a fragmented guest. Everything
else in the table is a chosen number or a consequence of keeping pixels inline, raw or base64, in snapshot **and** history.

## 3️⃣ From memory per pixel

Ten 12 MP photos are 480 MB raw, two are 96 MB. As held RGBA that fits a 2 GiB desktop grant and a 512 MiB phone grant.
The peak does not: 145 B/px × 12 MP = 1.74 GB, so a phone (usable about 435 MiB at the 85 % refusal line, less the program)
cannot take one 12 MP photo today, and a 1 GiB desktop takes about 6 MP. Largest picture per grant at 145 B/px, ignoring what
the document already holds: 512 MiB → 3.1 MP, 1 GiB → 6.3 MP, 2 GiB → 12.6 MP. A full-size 12 MP import on a phone needs at
most about 30 B/px at the peak, which only tiled processing reaches.

Copies that can go, in order of weight (from `picture-memory.json` and `pixel-mutation-copies-2026-12-27.md`):

1. Operation log as base64 text (10.7 B/px): store blob references.
2. Scene assets lane carrying the image inline, its memo and quoted base64 (≈21 B/px): send tile references.
3. PNG encode for the scene (rows, deflate, zlib, file: 16 B/px): encode per tile.
4. `diff_add_asset` and `mint_raster_image_child` clones (8 B/px): share the decoded `Arc`.
5. `encode_op`'s DSL copy and whole buffer (8 B/px): the store message stage keeps the paged source.

## 4️⃣ Design: pixels as tiles in the blob store

Numbers alone cannot reach the goal: ten 12 MP photos need 480 MB at rest and the archive holds each image 2.6 times.

1. An image asset holds `width`, `height` and a tile manifest (128² tiles, blake3 address each, PNG or raw encoding). No pixels
   in snapshot, history or operation.
2. Tiles live in the existing blob store (folder on desktop, IndexedDB in the browser), pinned while the document or its
   history refers to them; `storage.persist` and `storage.estimate` set the bound. Sync uses the blob frames already there.
3. `AddLayerAsset` carries the manifest (12 MP ≈ 750 tiles ≈ 30 KB), so the archive, history, sync lane and checkpoint limits
   stop depending on pixels, and the 4 MP fit goes.
4. Import decodes row bands into tiles and drops the band; render, paint and export read the tiles they touch through a
   resident cache sized from the grant. Peak per import becomes band + cache, not picture × 145.
5. Over a limit the import stops before decoding, from the header, and offers "Import at W × H" (the fitted extent), in
   English and German, naming the limit, the used and the free bytes. Accepting runs the same import with that extent.

Existing pieces: `✏️editor/🫙️image-tiles` (store/load jobs), the hub blob frames, the browser blob cache. Missing: a manifest
child in the model and its codecs, tiled readers in render and paint, the streaming decoder sink, the ask dialog. All of it
needs a compiler and a schema change across the codecs; none of it was written blind.

## 5️⃣ Done now, in `~/.l/raster/second`

Refusals name the limit that was hit and how much of it is used. The limits themselves are unchanged: raising them without the
tiled store would turn refusals into out-of-memory traps or unloadable documents.

## 6️⃣ Open, small and independent of tiles

- Raster should declare `wantedBytes` 2 GiB so a desktop grants it.
- `SYNCABLE_IMAGE_BYTES` should be the atomic group maximum, so the person is told the truth about sync.
- `HISTORY_DOCUMENT_BYTES` (80 MiB) and the archive (128 MiB) disagree.
- ae26c5eb8112e9deb sees one of three 2000² imports land, which matches a 24 MiB budget, i.e. a 512 MiB or missing grant on
  that host. Check what `instance-open` delivers there.

## 7️⃣ Changes made after the inventory (2026-12-28, `~/.l/raster/second`, not compiled)

- Raster declares `wantedBytes` 2 GiB; the device class still caps it.
- Raster's sync promise is 8 MiB less the 4 KiB reserve. The hub takes 8 MiB per command (`db max_command_bytes`), but the client
  withheld only operations above 64 MiB, so it sent what the hub refuses. Rust and TS now withhold above 8 MiB − 4 KiB.
  Correction of section 1: the 8 MiB "atomic group" lane (`edit-lane`) is not mounted in Rust and not called in TS; the real
  bound is the hub database's command limit.
- Saved history: see section 8. Ceiling now 128 MiB and the writer refuses above it.
- The silent 4 MP fit is gone. The shell's existing "Import at W × H" offer (`port-ui-follow`, picked files) now applies from
  9,437,184 px, the picture that fills a desktop's image budget. Pasted, dropped, TIFF and PSD pictures above a limit are
  refused with the limit and its use. On a phone the guest budget is 4.7 MP while 145 B/px × 4.7 MP = 680 MB exceeds its
  512 MiB grant: the shell's memory bound covers picked files (≈3.7 MP), the other ways in do not.

## 8️⃣ Saved history: behaviour before this change (read, not reproduced)

- Writer: `encode_history_sealed` bounded only the record count, no bytes.
- Archive codec (Rust) and folder writer (TS): refuse an archive above 128 MiB.
- Reader: the document archive's history is decoded with `HistoryReadLimits::DOCUMENT`, `file_bytes` = 80 MiB.
- So a document whose history part lay between 80 and 128 MiB **saved and then did not open**. Raster reaches this by importing and
  deleting photos repeatedly, since history keeps every image. The data is still in the file; a reader with the higher ceiling
  opens it, so nothing is destroyed by the old build, but the person cannot get at it there.
- The same stale 80 MiB sits in two fixtures (`document-archive-authority`, `history-records`), now raised.
  `document-archive-authority` also still states a 256 KiB operation limit for the hub lane; not changed.

## 9️⃣ Implementation plan: tiles in the blob store

Starts when candidates 3 to 5 compile. Every step ends with `repo` check of the named crates for native and `wasm32`, then tests.

### Schema (first, `🧬️schema`, all formats from one source)

`RasterTileManifest { width u32, height u32, tile_side u32 = 128, encoding Raw | Png, tiles [TileHash] (row major), digest }`.
The asset entry becomes `{ child handle, manifest }`; decoded pixels are never part of a document. `AddLayerAsset { asset_id,
manifest }`. `WritePixelRegion { samples, runs }` becomes `{ region, tiles: [(index, TileHash)] }`; its inverse names the
previous hashes, so an undo costs 32 bytes per tile. Files: snapshot, diff, mutations in JSON schema, GraphQL, proto, record
DSL, binary protocol, SPR, TS twins.

### Codec

Text carriers print the manifest as one `tiles=[hex ...]` list; binary writes hashes as 32-byte fields. No pixel bytes remain, so
`encode_op`, the history, the archive and the sync lane become independent of picture size. Export of a self-contained file
(`.raster.json`, pack) adds a `blobs` section beside the document, streamed tile by tile; import takes it back into the store.

### Assets (handcrafted, no migration code)

The three example carriers and every fixture with inline images are rewritten by hand: each PNG stays next to its carrier; the
example source declares `(asset key, png)` and assembly tiles it into the blob store (as `example_media` does today). The
manifest hashes in the carriers are produced once with the tile encoder in a ticket script, checked against `blake3` of the
decoded tiles by an independent TS/Python oracle, and pasted into the carriers. `🐍️.py` of the sunset example gets the same.

### Order

| # | Step | Compile check | Proves |
| --- | --- | --- | --- |
| 1 | Manifest type in `pixels_tiles`: hash list, extent law, JSON fixture | `pixels-tiles` | hashes equal the oracle's |
| 2 | Blob pinning: who holds which hash (document, history, clipboard), native and IndexedDB twins | store, TS | no tile is collected while referenced |
| 3 | Raster schema, codecs, TS twins; assets carry manifest **and** pixels for this step only | schema, io crates | every format round-trips |
| 4 | Resident tile cache sized from the grant; tiled reader trait | model, host | eviction under a small grant |
| 5 | Composite and scene read tiles; scene lane sends tile references; Paint2dHost draws tiles (engine tiles exist) | io, renderer | same pixels as before (golden) |
| 6 | Paint, fill, filter, transform, merge read and write tiles | commands | same pixels, inverse restores hashes |
| 7 | Streaming decode (PNG rows, JPEG MCU rows) into tiles; `AddLayerAsset` carries the manifest; inline pixels removed | ingress, mutations | 12 MP import below a peak-memory bound |
| 8 | Budget authority: bytes in the blob store against `storage.estimate`, "Import at W × H" from it; drop `IMPORT` era constants | ingress, shell | ten 12 MP desktop, two phone |
| 9 | Sync: upload missing blobs before the command (`sync.blob-missing` exists) | store, hub | two clients see a 12 MP photo |

### Tests

Language-neutral fixtures: manifest of known pictures (oracle: independent blake3 and PNG decode in TS), codec round trips per
format, undo/redo hash identity, reopen after save with blobs, a missing blob refused with a notice, peak memory of a 12 MP
import measured in the wasm guest, two-client sync, quota full.

### Risks

- Steps 5 to 7 change the same hot code as open raster work; schedule them alone.
- A lost blob is a lost picture: pinning, `storage.persist`, and export with blobs must land in steps 2 and 3, not later.
- Browser quota and eviction on phones (Safari) are not under our control; the refusal must name the free bytes.
- Tiled filters with large radii need tile borders; flood fill already has a tiled implementation to reuse.
- One schema change across every codec; expect the compile checks of step 3 to dominate the time.
- Hub and other clients must be on the same schema (greenfield: no compatibility layer).

## 🔟 Tiled storage: step results (2026-12-28)

### Step 1 (manifest, extent law, tile store): exists, nothing to write

`semio-framework-pixels-tiles` (`🧰️framework/🔨️modules/🔲️pixels/🧱️tiles`, TS twin, schemas, fixtures) is the manifest of section 9:
`TiledImageRef { width, height, root }` over 128² tiles in blocks of 16×16, BLAKE3 addressed, up to 67 MP, with resumable
`EncodeJob`, `EditJob`, `ReadJob`, `TileWriter`. Its law `times_one_dab_in_a_4000_by_4000_image` already holds the target "an edit
stores only the changed tiles, the rest is shared": a dab adds at most the touched tiles, their blocks and one root.

### Step 2 (pinning, sync): exists for edits, not for snapshots

`Mutation::references()` puts `StoredReference::Image` on each envelope; the folder actor secures those trees
(`secure_images`), the hub lane uploads and fetches them (`🔄️sync/🫧️blob-transfer`), the browser blob cache pins by holder.
Read, not run. **Only envelopes are scanned**: an image named by a genesis or snapshot alone is not kept.

### Revised plan

No new store, tree format or sync path is needed. What remains is raster's schema and the three framework points below.

| # | Step | Owner | Compile check |
| --- | --- | --- | --- |
| 3a | Asset entry = `TiledImageRef` plus image header; `AddLayerAsset { asset_id, image }` declares `references()`; JSON/GraphQL/proto/DSL/binary and TS twins; carriers rewritten by hand | raster | model, mutations, io |
| 3b | Import writes tiles through the blob port as rows arrive and publishes the reference | raster | ingress, editor |
| 3c | A resident tile cache under the grant; decoded frames are no longer part of the document | raster | host, editor |
| F1 | **Opening a document brings the tiles it names before the first composite** (load is synchronous today; blobs answer asynchronously through `BlobTransfer`; `loadImageTiles` is a manual command) | framework document load / store replacement | store, plugin |
| F2 | **Genesis and snapshot references are kept and synced**, not only envelopes' | framework store actor, blob cache | store |
| F3 | A self-contained export carries the blobs; import puts them back | framework archive / raster io | spr, io |

Then steps 5 (composite), 6 (painting, filters), 7 (streaming decode; first pixels within a second: publish tiles row band by row
band), 8 (budget from `storage.estimate`), 9 (hub) as written in section 9.

Targets against this: 12 and 24 MP at full size need 3b+3c+5 (a 24 MP composite is 96 MB resident unless tiled); ten 12 MP
layers on a desktop need 3c's cache bound; history cost per photo falls from about 16 MB to one reference per edit.

## 1️⃣1️⃣ Added to the first compile of `second`

- 10,000 characters edited in a text layer, saved, reopened, exported to PDF and SVG.
- Through the running app: the 1,025th image and a text of 61,441 bytes refused visibly, document unchanged.

## 1️⃣2️⃣ Framework gaps, owner a5124e75a1a686cb5, `~/.l/raster/second` only

### Changed framework files (for the later landing)

- `🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🦀️.rs` and `🟦️.ts`: `document_references` / `documentReferences`.
- `…/🧱️byte-reference/🧪️tests/🦀️.rs`, `🟦️.ts`, `🧫️fixtures/🧺️document-references.json`.
- `🔨️modules/📡️replication/🎮️mutation/🦀️.rs`, `📦️packages/🦀️rust/🦀️.rs`: re-export.
- Browser blob cache gate (2026-12-28, TS only, see `browser-blob-cache-2026-12-28.md`):
- `🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/`: `🛟️retention/🟦️.ts`, `🛟️retention/🌐️browser/🟦️.ts` (new), `🗄️store/🟦️.ts`, `🧬️schema/🟦️.ts`, `🔣️.json`.
- `🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧱️blob-cache/🧪️tests/`: `🛟️retention/🟦️.ts`, `🧫️fixtures/🛟️retention/🔣️.json` (new), `🟦️.ts`, `♻️collection/🟦️.ts`, `🗄️indexeddb-double/🟦️.ts`.
- `🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/`: `📮️hub-outbox/🗄️durable/🟦️.ts`, `📮️hub-outbox/🔁️restore/🟦️.ts`, `📁️folder/🌐️browser/🗄️indexed-db/🟦️.ts`, `📁️folder/✍️write/🟦️.ts`, `🫧️blob-transfer/🟦️.ts`, `🫧️blob-transfer/🚚️document/🟦️.ts`.
- `🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/`: `🟦️.ts`, `🫧️images/🟦️.ts`.
- `🛍️products/💻️os/🔨️modules/📡️spr/📜️history/`: `📇️head/🟦️.ts`, `🧪️tests/📇️head-record/🟦️.ts`.
- `🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`: `📚️DocumentLibrary/🪝️shell/🟦️.tsx`, `🏛️ShellHost/📤️document-transfer-tabs/🫧️byte-files/🟦️.ts` (+ `🧪️tests/custody.test.ts`), `🛠️ShellHelpers/🗄️document-originals/🟦️.ts` (+ test), `🛠️ShellHelpers/🗂️byte-file-import/🟦️.ts` (+ test).

### Gap 2: state

Done: the one definition of which blob trees a document needs (snapshot names plus retained history; an unreadable line
refuses the answer), with a five-case fixture. The TS twin ran under node (5/5); Rust is not compiled.

Not done, because a host cannot read a snapshot: the saved document must carry the snapshot's own references. Needed, in order:
1. `ArtifactSnapshot::references()` (default none) beside `Mutation::references()`.
2. The history writer stores them as a record of the `.spr` (both codecs, Rust and TS), rewritten at each save and compaction.
3. Folder `secure_images`, hub upload/download and the browser cache holders call `document_references`.
4. Collection: the native blob folder has none today; the browser's `collect(live)` takes the same set.
5. Tests: save, drop history, collect, reopen; and a device given only the snapshot.

Today's exposure (by reading): raster names no blobs yet, and the native folder never collects, so nothing is being lost now.
The browser releases a holder's pins into the evictable cache on acknowledge; that is the path to close for any app that does
keep blobs by reference.

### Gaps 1 and 3: not started

## 1️⃣3️⃣ Gap 2, continued: the saved file carries the snapshot's references

Written in `~/.l/raster/second`:

- `📡️spr/📜️history/🦀️.rs`: optional record `REC_REFERENCES` (0x47, reference lines joined by `\n`), written from the new
  `EncodeOptions.stored_references`, covered by the head seal, read by `history_stored_references` without decoding edits;
  an unreadable line or a second record refuses the file. Not compiled.
- `📡️spr/📜️history/📇️head/🟦️.ts`: `REC_REFERENCES`, `historyStoredReferenceLines`, seal coverage. The reader ran under node
  (read, empty, duplicate refused). Test added to `🧪️tests/📇️head-record/🟦️.ts` (vitest, not run).

Open, in order, to finish gap 2:

1. A snapshot names its blobs: a method on the artifact's snapshot type (default none), threaded to
   `print_document_spr_sealed`, which fills `EncodeOptions.stored_references`; the loader compares the record with what the
   decoded snapshot names and refuses a disagreement visibly. There is a precedent for asking the app:
   `read_state` part `archive-byte-references-v1` (`🔌️plugin-app-impl`) already answers the byte files of a snapshot.
2. Hosts: folder `remember_archive_images` adds the record's images; hub upload and download, browser drawings likewise, all
   through `document_references`.
3. Browser cache: a blob turns evictable only when `document_references` does not name it AND it is confirmed stored
   elsewhere; on the static website (no hub) never. `acknowledge` in `🧱️blob-cache` currently moves a holder's pins to the
   evictable store without either check. Test both cases.
4. Collection test: save, drop history, collect, reopen; second device with the snapshot only.

Gap 1 (resumable opening) and gap 3 (export with tiles, counted in the publication size check of a4c389e2ebcb05755): not started.

## 1️⃣4️⃣ Gap 2: the record is required and filled (2026-12-28, a-cache; Rust not compiled)

Behaviour, open points and files: `browser-blob-cache-2026-12-28.md`. Framework files added to section 12's list:
`📡️spr/📜️history/{🦀️.rs,🧬️schema,📇️head,🛬️decode/🗂️file}`, `📡️spr/🔌️io`, `📡️spr` history tests and the
`🧺️snapshot-references` fixture, `🏪️store/🚪️io/🦀️.rs` (`ArtifactStoreSnapshot::references`),
`document-spr-pack-and-history-composition`, `⚙️engine/…/📑️delegating-operations-and-publication`, salvage test, renderer
`📥️document-load-effects`, `🎞️media-import`, `📚️DocumentLibrary/🧱️unreadable-document`; shooting `🚪️io/💾️binary/📸️snapshot`.
Second round: also hydration `📦️pack-scan-and-fold`, `🏪️store/🔄️sync/🖥️native/🎭️actor` (blobs, folder persistence, hub
bootstrap), worker `🚀️artifact-bootstrap`, `🫧️blob-transfer/🚚️document`, `📁️folder/✍️write`, about 35 plugin crates and hub
files for `empty_document_spr`, shooting mutations.
Third round: `🔨️modules/🛰️backbone/🔀️message`, store `🔗️backbone` (and retirement), space-member factory and macros,
`📜️space-history` (+ Cargo dependency on store projection), `🚪️io/🧭️io-mechanism`, `🔄️sync/🫧️blob-transfer`, `📡️spr/🦀️.rs`,
`🖥️host` space catalog, MCP initial document, plugin `🪜️maintenance-ladder` and load codes, kernel notice labels and fixture.

Fourth round: worker `🚀️artifact-bootstrap` (+ `🫙️incomplete-pair` test), shell `📬️document-event-messages` (+
`🕳️snapshot-incomplete`), kernel notice fixture and schema, hub `🧪️tests/🔬️bin-unit` testkit and canonical-pair laws. Full
file list per owner: `storage-files-a3df-2026-12-28.md`.
