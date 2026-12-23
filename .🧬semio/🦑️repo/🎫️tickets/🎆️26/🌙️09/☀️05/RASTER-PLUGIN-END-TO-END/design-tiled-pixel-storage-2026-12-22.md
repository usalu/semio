# Tiled, content-addressed pixel storage (design, 2026-12-22)

Design only. No source changed, nothing built, nothing run or timed. Sizes are arithmetic. Section 12 separates what was read in source from what is assumed.

Short names:
`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`
`P` = `🧰️framework/🔨️modules/🔲️pixels`
`R` = `🧰️framework/🔨️modules/📡️replication`
`X` = `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any`
`I` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖼️image`
`H` = `🌎️hub`
`FS` = `M/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync`

## 0. Summary

- An image is a small reference `{width, height, root}` to an immutable two-level hash tree of 128x128 tiles.
- Tiles and tree nodes are blobs addressed by BLAKE3 of their raw bytes, at most 65,536 bytes each. They live outside the log, and the log and snapshot hold references and intents only.
- A layer image is a value that needs no pixels to compute: a stored reference, or an input plus the intent applied to it (section 4). **No fold (diff, inverse, replay, undo, hub codec) ever reads a tile.** Pixels are produced outside every fold by one materializer.
- Blobs are durable before the log names them, and on the hub before the envelope that names them is submitted.
- Long sessions reopen through sealed log segments plus persisted checkpoints, which are cheap because a snapshot is only references.
- First slice (S0) needs none of this and stops the usual loss: derived inverses no longer go on the wire or into the log.

## 1. What exists today

| Thing | Where | State, and use here |
| --- | --- | --- |
| Pixels | `I/🧬️schema/📸️snapshot/🦀️.rs:48-52,75` | `SemioImageFrame.rgba8: Vec<u8>`, base64 in text. Replaced by a tiled reference. |
| Asset in raster | `X/🧬️schema/🖼️asset-content-and-patch/🦀️.rs:17,209` | `ArtifactChild<SemioImageSnapshot>` with a local owner; `raster_image` clones the whole snapshot. |
| Identity | `X/🧬️schema/🔑️content-hash/🦀️.rs:99-142`; `content_id` in `.../🔗️member-link-resolution-and-blob-store/🦀️.rs:14` | SHA-256 over every pixel on each commit. |
| Guest `BlobStore` | same file, `:79,162` | `put/get/has/delete`, BLAKE3. Reuse the trait. |
| Implementations | `M/🏃️run/📡️channel-ports/🦀️.rs:60-101` (file per hash); `FS/🦀️.rs:596-630` (events in the folder log) | `FileBlobStore` writes without temp file or fsync (`:78`). The event-log `get` reads all events. Neither is enough as it is. |
| Blob page batch | `FS/📦️blob-batch.rs:10,19` | Pages of at most 65,536 bytes, BLAKE3, cancel, one sync. Its cancel and sync discipline is reused; its event-log carrier is not. |
| Plugin blob effects | `M/🔌️plugin/🧬️schema/📜️host-async.wit:53-55`, `📜️blob-custody.wit:4` | `blob-load`, `blob-write`, leased paged read and write. The guest to host hand-off. |
| Scene content | `M/🔌️plugin/🪟️window/🦀️.rs:257,334,425`; `M/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/🧊️content/🟦️.ts` | Content-addressed text on request, with progress and `gone`. Only for the world3d meshes lane, text only. Reuse the request pattern for tiles. |
| Tile compositor | `P/🧩️compositing/🦀️.rs:56,58`; `🔲️tiles/🦀️.rs:5` | 256 pixel output tiles, damage by tile. Sources are contiguous (`CompositeInput.images`, `:41`). |
| Hub space-scoped CAS | `H/🗿️artifact-authority/🧱️chunk-cas/🧬️object-model/🦀️.rs:6,60`; `🚪️storage-port/🦀️.rs:20`; `H/📇️directory/🔌️port/🧺️artifact-cas/🦀️.rs` | Chunk and manifest kinds, filesystem, sqlite, postgres, neo4j, reservations and delete fences. The hub tile store. |
| Hub db payloads | `M/🛢️db/🗄️storage/🧱️io-core/🗃️storage-capabilities-and-traits/🦀️.rs:111`; GC `M/🛢️db/🗜️compact/💰️budget-lease-retention-and-index/🦀️.rs:192` | Not space scoped, and GC traces only WAL `CasRef` records. Not used for tiles. |
| Original upload | `H/🏗️bootstrap/🔌️document-socket/📦️original-upload/🦀️.rs` | Paged upload on the document socket with cancel. Model for the protocol. |
| Browser cache | `M/🏪️store/👷️worker/🧱️blob-cache/🟦️.ts:17,122` | IndexedDB, 512 MiB LRU eviction, no caller yet. Fine as cache, unsafe as the only copy. |
| Folder log | `FS/🦀️.rs:183-245,410` | Append-only; every save appends the whole archive. No compaction found. |
| Envelope | `R/🔗️causal/🦀️.rs:58,852-853` | `diff` and `inverse` inline; 262,144 batch, 1 MiB pending. |
| Inverse persistence | `M/🏪️store/🔄️sync/🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs:211`; `M/🏪️store/🚪️io/📝️text/🛂️history-messages-and-persisted-validation/🦀️.rs:387`; `.../📦️document-spr-pack-and-history-composition/🦀️.rs:53-58` | Inverse bytes stored per edit; an empty one is already representable (`:211`). |
| Reopen bound | `M/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs:50-53`; `M/📡️spr/🧵️channel/📦️archive/🧬️schema/🦀️.rs:2-3` | 8,192 records, 16 MiB. |
| Records per edit | `M/📡️spr/📜️history/🦀️.rs:630-680` | A string dictionary frame plus an edit frame for an edit with new strings, so about 4,000 edits. |
| Guest limits | `M/🔌️plugin/🖥️host/🔧️engine/🦀️.rs:81`; `🧰️framework/🔨️modules/⏱️trace/🧮️memory/🦀️.rs:55` | 512 MiB linear memory; 64 KiB largest contiguous request. |

## 2. Tile size and encoding

**128x128 RGBA8, at most 65,536 bytes raw.**

- A raw 256x256 tile is exactly 262,144 bytes, so with framing it never fits one message. Using 256 would force either paging or compression that must succeed.
- 65,536 equals the guest's contiguous request ceiling and the folder blob page limit. A tile needs no paging anywhere.
- Four tiles make one 256 compositor tile, so damage stays aligned.
- A brush dab rewrites about a quarter of the bytes a 256 tile would.
- Cost: four times as many references (3,072 instead of 768 for 8192x6144). The tree in section 3 makes that irrelevant for payload size.

**Identity bytes and stored bytes are raw; compression is a property of one transfer.** The address is BLAKE3 of the uncompressed clipped tile (`w x h x 4`, edge tiles not padded), so two encoders cannot disagree. No blob carries a prefix byte: a raw tile is 65,536 bytes and a prefix would make it 65,537, over the bound. A store keeps exactly the raw bytes, so the file or row for an address is the same on every machine and nothing records an encoding at rest. A wire frame states the encoding of the bytes it carries (`BlobPut`/`BlobData.encoding`: raw, or `🗜️deflate` fixed code when strictly smaller), and the receiver verifies the hash after inflating, output bounded to 65,536.

The tree node does not carry the encoding, because the node address would then depend on which compressor wrote the child (the TypeScript side has none), so equal pixels would get different roots and the witness rule of section 4 and deduplication would fail; the root blob has no parent to carry its own, and blobs outside the tree have no node at all. The price is disk space: stored tiles are not compressed.

**Costs (assumed, to be measured in S2):** BLAKE3 of one tile well under 1 ms in wasm; fixed-code deflate of one tile about 1 ms. A commit hashes only the touched tiles, their nodes and one root, instead of the whole layer.

## 3. Schema, identity, sparse and uniform tiles

Schema first in `P/🧱️tiles/🧬️schema/` (new module): JSON, Rust, TypeScript, proto, GraphQL.

```
TiledImageRef { width: u32, height: u32, root: bytes32 }

root blob  = "SMTR" u8 version=1, u32 width, u32 height, u8 format=rgba8,
             entries: one per 2048x2048 block, row major
node blob  = "SMTN" u8 version=1,
             entries: one per 128x128 tile of its block, row major (at most 16x16, clipped to the image)
entry      = 0                      every byte zero
           | 1 r g b a              every pixel this value
           | 2 hash[32]             blob (node in the root, tile in a node)
```

- Tile edge 128 and block edge 16 are fixed by version 1.
- **Canonical form, enforced by every writer and checked by the hub:** an all-zero tile is `0`, a single-colour tile is `1`, a block whose tiles are all the same `0` or `1` value is that entry in the root. Exact bytes are preserved: transparent pixels with non-zero colour are `1`, not `0`.
- **Identity of stored pixels** is the root hash. It depends only on size, format and pixels. The identity of a layer value is in section 4; the raster asset key `image-<16 hex>` is taken from it.
- Sizes: a node is at most 8,448 bytes, a root under 2.2 KB (sides are at most 16,384, so at most 64 blocks). A dab writes one tile, one node and one root.
- A blank layer of any size is one root of `0` entries.
- `SemioImageSnapshot` keeps `schema, width, height, colorspace, bit_depth, icc, metadata`; each frame becomes `{delay_ms, image: TiledImageRef}`. ICC above 65,536 bytes becomes a blob too.
- The child keeps its handle. Its local owner holds the layer value only; resident tiles belong to the materializer's cache.

## 4. Layer values, forward and inverse

```
Ref        = TiledImageRef {width, height, root}
LayerImage = Stored(Ref)
           | Derived {id, width, height, inputs: [LayerImage], intent, witness?}
id         = BLAKE3("SMTD" || input ids || BLAKE3(intent))       id of Stored = its root
witness    = {input: [value id of each input], result: Ref}
```

The size of a Derived value follows from the intent and the input sizes alone (paint, fill, filter keep it, rotate swaps it, crop states it, flatten and merge state it in the intent). An intent that would not (resize to "fit content") states the size it chose.

| Edit | Forward | Inverse |
| --- | --- | --- |
| Paint, erase, fill (flood, selection), filter, transform | intent + witness | `set-layer-image{layer, target, previous value}` |
| Flatten, merge down | `flatten{layer ids}` intent (affine matrices as numbers) + witness | removed layer records and order |
| Import, paste | `add-layer{record, image: Ref}` | `delete-layer` |
| `write-pixel-region` | stays for external writes up to 65,536 bytes of samples; larger ones are `set-layer-image` | region, as today |

**Fold rules**, all pure and synchronous:

- **Edit:** when `witness.input` equals the value id of the current input (stored or derived), the new value is `Stored(witness.result)`. Otherwise it is `Derived`.
- **Inverse:** puts the previous value back, Stored or Derived.

A replica that reaches the normal case (no concurrent edit on the layer) sees only `Stored` values, folds in O(1) and computes nothing. Concurrent strokes are both kept: the second one's witness no longer matches, so the layer is `Derived` until somebody edits it again.

**The materializer** turns a value into a `Ref`: a resumable job over the tiles crate with a bounded blob cache, progress and cancel, outside every fold. It materializes inputs first; a node whose inputs equal its witness base **is** the witness result and is not computed. Results are remembered as `id -> Ref` (local, rebuildable). A blob that is not there makes the job `Pending`; history and messages are untouched.

**The author** of an edit materializes the current value in the raster preparation job, which already suspends, and witnesses its edit against that value's id. A layer that was `Derived` is therefore `Stored` again after one more edit. A result equal to the input root is not committed (the "nothing changed" warning, which moves here from `diff`). There is no settle edit: it would need store changes (committing any edit clears the redo stack, `M/🏪️store/⚙️engine/🧳️bundle/🦀️.rs`; the retained one-item preparation admits the Document lane only; default undo would take it as the last local edit).

### Selections

An intent may carry a selection with raster's meaning: coverage 0 to 255 per pixel, a soft value blends, 0 is untouched and blocks a flood, geometry refuses one, and a selection reaching past the image (or a mask of another extent) is refused in the fold.

```
Selection = Spans([{start, length, coverage}])   at most 512, disjoint, ascending, row-major
          | Mask(Ref)                            tiles of the input's extent, coverage in alpha
```

The author picks the form; it is part of the recorded intent, so both forms of one selection are different value ids with the same result. 512 spans are at most 4.6 KB, so an edit stays far below 65,536 bytes; a canvas-sized or soft selection is a mask of a root, a few nodes and the tiles along its edge. Replaying needs the input, the intent and, for a mask, its blobs: they are uploaded before the edit like witness tiles (S4).

### Determinism

A witnessed root is a recorded fact and needs no recomputation to agree. Only `Derived` nodes are computed independently, by wasm32, native and another user, and those must give the same root.

Already exact (IEEE 754 basic operations, `sqrt`, `floor`, `ceil`, `round`, `min`, `max`, `clamp`, integers; Rust never fuses them, the kernels use no `f32`, `mul_add` or fast math): source over, erase, alpha brush, brightness, saturation, grayscale, invert, threshold, posterize, blur, sharpen (`P/✍️editing/🦀️.rs:78-250`; blur sums are integers), bilinear sampling, rotate, flip, crop, flood selection (integers, result independent of visit order), brush coverage (a maximum, independent of segment order), matrix multiply and inverse.

| Platform dependent | Where | Made exact by (slice S5b) |
| --- | --- | --- |
| `f64::hypot`, `Math.hypot`: library function, not correctly rounded | brush coverage, every paint and erase (`✍️editing/🦀️.rs:113`, `🟦️.ts:391`) | `sqrt(dx*dx + dy*dy)`. Axis-aligned segments are exact either way |
| `2.0.powf(amount * 4.0)` | contrast (`:246`, `🟦️.ts:148`) | one first-party `pow` using only basic operations and exponent bits, the same algorithm in Rust and TypeScript, pinned by a fixture of all 256 inputs per amount |
| `powf(1.0 / amount)` | gamma (`:248`, `🟦️.ts:150`) | the same `pow` |
| `to_radians().sin_cos()`, `hypot` | layer frames (`🧩️compositing/📐️frames/🦀️.rs:10,18`), reached by flatten and merge | the intent carries the six matrix numbers the author computed, never angles |
| `-0.0` against `0.0` in an id | intent encoding (JavaScript text drops the sign) | normalised to `0.0` before hashing; numbers are hashed as their 8 bytes |
| `usize` of 32 bits on wasm32 | indexes | at most 2^26 pixels per image; byte counts that can exceed 2^32 use `u64` |

**A witness that disagrees with a recomputation.** The recorded root wins everywhere: it is what the history says, and every replica has the same history. The disagreement is detected whenever a node with a matching witness is computed anyway (asked for because the witnessed blobs are missing, or by a verification run; the checkpoint writer verifies the nodes it computed). The result is the diagnostic `raster.image.witness-mismatch`; the recomputed pixels are never shown in place of the recorded ones, and if the recorded blobs cannot be had the layer stays pending.

### Length of an intent chain

A checkpoint never rewrites a value: a replica that loads it and one that replays from genesis must hold the same snapshot. A checkpoint may hold `Derived` values.

- A chain grows only by edits that were concurrent with another edit of the same layer, and the next edit of that layer by anyone who has materialized it collapses the chain. Undoing or removing an old edit makes the later edits of that layer `Derived` until then.
- Every replica materializes `Derived` values for display and keeps `id -> Ref` in its local, rebuildable cache.
- **Worst case for a late joiner with no tiles:** it fetches the newest stored tiles under the chain and computes every node of the chain once. A stroke costs the tiles under its bounds, a fill, filter or transform of an 8192x6144 layer 3,072 tiles read and written each.

### Equal pictures no longer share an identity

Two values that look the same can have different ids. Checked by name search in raster:

| Depends on content identity | Where | Effect |
| --- | --- | --- |
| Asset key is a hash of the pixels | `🔺️diff/🖌️repaint-canvas/🦀️.rs:147-153`, host `🔲️pixel-result`, mask-from-selection, merge, flatten | becomes a hash of the value id (S7) |
| Loading checks child id against the content hash | `🚪️io/📝️text/📸️snapshot/📦️record/🦀️.rs:105-118` | checks the id against the value instead (S7) |
| Release of an image no layer shows | `released`, `🖌️repaint-canvas/🦀️.rs:157` | by key reference, unaffected |
| "Filter changed nothing" by comparing pixels | `🌈️apply-filter/🦀️.rs:117` | moves to the author's preparation |
| Sharing of equal pictures in the pool | asset map, 64 entries | only saves entries; equal tiles still share one blob |

Replicas compare the symbolic values, which they all fold identically. Nothing else was found; tests that expect one key for equally looking pictures made differently were not searched.

Every payload is small and independent of the image size. The exception is a long stroke or a large selection-span list, handled by the spill in S9.

## 5. Persistence, garbage collection, storage

**Order, on every medium:** (1) tiles, then nodes, then root, durable; (2) then the log, archive or envelope that names them. A crash between the two leaves unreferenced blobs, never a missing one.

So the store can do this without plugin code, the envelope and history edit gain `references: [Ref]` (every stored image the diff or inverse names, including those under a Derived value and witness results). Tree structure is framework format, so the actor and hub walk it themselves.

**Native folder:** `<folder>/.semio/blobs/<2 hex>/<62 hex>`, one file per blob holding its raw bytes, written temp, `sync_data`, rename; directories synced once per batch; cancel checked between files (crate `semio-framework-blob-folder`). Not inside `events.semio`: that file is read whole to find a blob and grows with each save.

**Shared folder across machines:** blob files are immutable, but replication can deliver the log before a blob. A reader treats a named but absent blob as **pending** (placeholder tile, retry, visible count), never as corruption.

**Browser:** IndexedDB with two stores. `pinned`: blobs named by anything not yet acknowledged by the folder or hub, never evicted, transaction `durability: "strict"`. `cache`: the existing LRU. Ask `navigator.storage.persist()`. A blob moves from pinned to cache only after the acknowledgement. Folder binding in the browser: blobs are sent to the host route before the archive is staged. A quota failure refuses the edit (section 9).

**Hub:** new `ArtifactCasObjectKind::Blob`, keyed `(space, Blob, blake3)`, verified on put, through the five existing backends (memory, filesystem, SQLite, PostgreSQL, Neo4j). Blobs are keyed by space, not by document: deleting a document removes none of them.

**Garbage collection.** Roots are: every reference in the retained log (forwards, inverses, all lines, reverted edits), every checkpoint, the genesis pack, the outbox, the unsaved archive, clipboard and live stores. Undo history therefore keeps its tiles as long as the edit is retained.
- Version 1: **no automatic deletion** in a folder or on the hub; on the hub nothing removes a blob yet (keys are per space, so document deletion leaves them and a space's quota use only grows); in a folder blobs go only with the document. Deleting in a replicated folder while another machine is writing is not safe without coordination.
- Version 2 (S11): an explicit, cancellable "clean up storage" action: mark from all roots, delete unmarked blobs older than 24 hours; on the hub under the existing delete fences.
- Growth estimate: a 200 pixel stroke touches 4 to 9 tiles, about 260 to 590 KB of raw blobs. 1,000 strokes are 260 to 590 MB. Today the same session cannot be saved at all.

A document is self-contained only with its blobs. Archive export, space pack, clipboard across documents and copy of a document must carry the closure of its references.

## 6. Sync

New binary frames on the document socket, next to `Commands`:

```
BlobQuery { request, hashes[<=1024] }   -> BlobMissing { request, hashes }
BlobPut { hash, encoding, bytes }       -> BlobAck { hash } | BlobRefused { hash, code }
BlobGet { hashes[<=64] }                -> BlobData { hash, encoding, bytes } | BlobAbsent { hash }
```

- One blob per frame, under 70 KB. `CreditGrant` bounds what is in flight. Blob traffic has its own lane so presence and strokes are not starved.
- **Upload before naming.** The actor walks `references`, asks what is missing, uploads tiles, nodes, roots, then submits the envelope. The outbox order (causal) is unchanged.
- **Resume:** ask again. Content addressing needs no offsets.
- **Progress:** bytes and tiles of the missing set, known after the query.
- **Cancel:** long operations (import, flatten, merge, large filter) upload while they compute and commit the edit only afterwards. Cancel before the commit leaves only unreferenced blobs and does not block later strokes. After the commit the edit is local truth; it can be undone, not withdrawn.
- **Second user:** sees nothing of the edit until its envelope arrives. During a long upload presence shows "name is adding an image, 40 %". After the envelope, tiles are fetched viewport first; a layer whose tiles or computation are not complete is pending (section 9).
- **Short disconnect:** edits apply locally, blobs stay pinned, upload continues on reconnect.
- **Hub validation,** per envelope before commit: every reference root exists in this space; every node and tile it reaches exists, has the length its position implies, and the tree is canonical. A validated node is remembered (immutable), so a dab validates one new tile and one node. Refusal `sync.blob-missing` is transient: the client queries and uploads again. `BlobMissing` answers only for the asking space, so it cannot probe other tenants. Per-space byte quota is enforced at `BlobPut`.
- The hub checks the declared `references`. Whether a payload names something undeclared can only be told by the package codec; add a `references(payload)` export to `M/🔌️plugin/🧬️schema/📜️codec.wit` and compare.

## 7. Long sessions

The bound is 8,192 records, about 4,000 edits, and the 16 MiB archive. With S0 a stroke is about 5 KB of log, so about 3,000 strokes fit 16 MiB.

- S1: derive the record limit from the byte ceiling instead of `MAXIMUM_MEMBERS * 8`. Small, immediate.
- S10: **sealed segments plus checkpoints.** When the active log reaches 4,000 edits or 4 MiB it is sealed, stored as blobs, and listed in the archive with its hash and frontier. A checkpoint stores the projection at that frontier and its accumulators; it holds layer values as they are (section 4), mostly references, kilobytes. Reopen loads the newest checkpoint and replays the active segment; older segments are read page by page, with progress, only for history view or an undo that reaches them. A revert of an older edit starts from the checkpoint before it.
- Genesis and history identity do not change, so this is paging, not history rewriting.
- The folder log should replace superseded archive events (rewrite with `atomic_replace`) instead of appending every archive; without that the disk grows with the square of the session.
- Hub check-in pairs (`H/🏗️bootstrap/📌️check-in/🦀️.rs:117`) become small for the same reason.

## 8. Memory

8192x6144 = 50,331,648 pixels = 201,326,592 bytes per layer, 3,072 tiles. Ten layers: 1.9 GiB raw, which cannot be resident in a 512 MiB guest. Tile tables: about 100 KB per layer.

**Import peak (baseline PNG or JPEG):**

| Held | Bytes |
| --- | --- |
| Encoded source, one binary copy | up to 64 MiB |
| Decoder window | under 1 MiB |
| One band of 128 rows (two when a flipped or rotated image is not tile aligned) | 4 to 8 MiB |
| Tile table | 0.1 MiB |
| **Total above baseline** | **about 70 to 75 MiB** |

Tiles are hashed and handed to the host as each band completes, so the image never exists whole. A 90 degree EXIF rotation turns a source band into an output tile column. Progressive JPEG needs its coefficients, 150 to 300 MB at 50 MP, and stays near the limit; refuse above a measured bound.

**Materializer:** one blob cache of a stated size (first in, first out; at least 2 MiB, 4 MiB in the proof, 96 MiB a reasonable default in the guest) plus one job. New blobs go to the host as each tile is done. One job holds:

| Operation | Working set |
| --- | --- |
| Paint, erase | one tile |
| Colour filter, blur, sharpen | one tile with its halo (at most 160x160) and its result |
| Rotate, flip, crop | the source window of one output tile |
| Flood fill | two bitmaps of 2 KiB per reached tile, 12 MiB at most for 8192x6144, and one tile |
| Resize | the whole source today (see S5b) |

Uniform and empty tiles never take a blob. Snapshots, undo and the prefix ring hold values only.

The page needs its own rule: upload only visible tiles at the current zoom, from a locally derived mip pyramid. The pyramid is never part of the document.

## 9. Limits, pending layers and refusal

| Limit | After this design |
| --- | --- |
| Side | 16,384 (`P/🖼️image/📜️contract/🦀️.rs:3`) |
| Pixels per layer | 64 Mi for tiled images. `MAX_IMAGE_PIXELS` (`:4`, 16 Mi) stays for codecs that need one buffer; `validate_extent` also guards the whole-image kernels, which are only given windows (S5b) |
| Encoded import file | 64 MiB after binary ingress (today 16 MiB, `X/✏️editor/🎮️commands/📥️import-png/🦀️.rs:7`) |
| Layer images per document | 64 (`RASTER_OWNED_MAP_CAPACITY`) |
| Export download | 32 MiB of base64 (large-exports note), unchanged by this work |
| Storage | disk, browser quota, hub space quota |

Refuse **before** the edit is accepted: at command admission compute pixels, worst-case new tiles and bytes from the header or the selection, ask the blob store to reserve, then run.

### What the user sees while a layer is pending

The canvas draws the last materialized picture of the layer, dimmed and hatched, or a checkerboard when there is none, with a label on the layer and in the layer list (also as text for screen readers, never colour alone).

| State | English | German | Control |
| --- | --- | --- | --- |
| Computing | Updating layer: {done} of {total} tiles | Ebene wird aktualisiert: {done} von {total} Kacheln | Cancel / Abbrechen |
| Cancelled | Update paused. | Aktualisierung angehalten. | Resume / Fortsetzen |
| Waiting for blobs | Waiting for parts of the image. | Warten auf Teile des Bildes. | Cancel / Abbrechen |

A flood fill that returns to a tile does not count it twice. Cancel stops local computation only; it changes nothing in the document, and finished tiles and finished nodes are kept.

| While pending | Commands |
| --- | --- |
| Run at once (need no pixels) | move, rename, reorder, delete, opacity, blend mode, visibility, lock, layer transform, undo, redo, zoom |
| Wait, shown as queued with cancel | paint, erase, fill, filter, rotate, crop, flatten, merge, magic wand, colour pick, copy pixels, export, segment seal |
| Refused, when a needed blob cannot be had (offline and not stored) | the waiting ones, with `sync.blob-pending` |

A queued stroke keeps its preview over the placeholder and is applied to the materialized value when it is there.

| Code | English | German |
| --- | --- | --- |
| `raster.image.too-large` | This image has {pixels} megapixels. The limit is {limit} megapixels. | Dieses Bild hat {pixels} Megapixel. Das Limit sind {limit} Megapixel. |
| `raster.storage.full` | Not enough storage for this change. Free space and try again. | Nicht genug Speicherplatz für diese Änderung. Speicherplatz freigeben und erneut versuchen. |
| `sync.edit-too-large` | This change is too large to sync and was not applied. | Diese Änderung ist zu gross für die Synchronisierung und wurde nicht übernommen. |
| `sync.blob-pending` | Parts of the image are still loading. | Teile des Bildes werden noch geladen. |
| `raster.image.witness-mismatch` | A saved result of this layer could not be reproduced. The saved result is kept. | Ein gespeichertes Ergebnis dieser Ebene liess sich nicht nachrechnen. Das gespeicherte Ergebnis bleibt. |

## 10. Alternatives

| Alternative | Verdict |
| --- | --- |
| Spill large payloads to one blob each (save-and-reopen note) | Removes the message and archive limits with less work, but every commit still copies and hashes the whole layer, each state costs 200 MB, and imports stay under 64 MiB per buffer. Rejected as the model; kept only for oversized intents (S9). |
| Strip derived inverses only | Bounds painting, not imports, flatten, commit cost or memory. It is S0, not the end state. |
| Forward = result tiles, last writer wins | Cheap replay, but two users painting within 128 pixels lose one stroke. Rejected; the witness gets the cheap replay and keeps intent. |
| Folds read tiles and answer `MissingBlobs` when one is not resident | Most folds are synchronous loops that cannot stop, running again needs the working set resident, and a tile that never arrives has no good ending inside a fold. Rejected (`notes-missing-tiles-2026-12-22.md`). |
| A checkpoint replaces Derived values by their results | Replicas that load the checkpoint and replicas that replay would hold different snapshots. Rejected: a checkpoint keeps the values. |
| 256 pixel tiles | Matches the compositor, but raw size is over the message limit and over the 64 KiB request ceiling. Rejected. |
| Flat tile list in the document | 100 KB per layer per snapshot and per inverse; two refs of a 50 MP layer come near 262,144. Rejected for the two-level tree. |
| Raster-only tile type beside `SemioImageSnapshot` | Keeps a contiguous representation and its full copy for every reader. Rejected. |
| Tiles in the db `PayloadStorage` | Not space scoped, GC knows only WAL records and would delete tiles named by a checkpoint. Rejected. |

## 11. Implementation slices

Each leaves the tree compiling and working. "Fixture" means a language-neutral JSON file read by Rust and by a TypeScript test with a third-party check. `@noble/hashes/blake3` is in `node_modules`; add it as a dev dependency where used.

| Slice | Depends on | Parallel with | Owner |
| --- | --- | --- | --- |
| S0 keep derived inverses off wire and log | none | S1, S2 | store + raster |
| S1 record bound and folder log replacement | none | S0, S2 | spr + folder |
| S2 tiled image format | none | S0, S1 | pixels |
| S3a native / S3b browser / S3c hub blob stores | S2 | each other, S6 | three owners |
| S4 references, blob frames, ordering, hub admission | S3a, S3b, S3c | S5, S6 | replication + hub |
| S5 materializer (pixel job outside the folds) | S2 | S3, S4, S5b | pixels |
| S5b exact and window-sized kernels | none | S3, S4, S5 | pixels |
| S6 raster readers go through one asset accessor | S2 | S3, S4, S5b; split by raster crate | raster |
| S7 switch the representation | S3a, S4a, S5, S5b, S6 | nothing that touches raster | one owner plus separable readers |
| S8a streaming import / S8b tiled compositor / S8c tile display | S7 | each other | three owners |
| S9 oversized intent spill | S4 | S8, S10 | store |
| S10 segments and checkpoints | S7 | S8, S9 | store + spr |
| S11 cleanup, quota, notices | S7, S10 | S9 | store + hub |

**S0. Stop losing painting sessions.** A mutation kind declares its inverse derived; derived inverses are written empty in envelopes, the spr log and the outbox, and recomputed by replay (it already does, `.../💧️hydration-step/🔁️replay-and-targets/🦀️.rs:60`). Raster declares paint, erase, fill, filter, transform and `write-pixel-region`. A forward that would exceed 262,144 (stroke over about 12,000 points) is refused before commit with `sync.edit-too-large`.
Files: the `Mutation` contract and `M/🏪️store/🔄️sync/🧵️backbone-worker-wire-and-history-envelopes/🦀️.rs`, `M/🏪️store/🚪️io/📝️text/🛂️history-messages-and-persisted-validation/🦀️.rs`, `🔁️replay-ops-and-document-parsing/🦀️.rs:180` (the text form demands an inverse record), the envelope emit sites (`M/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/📤️emit/🦀️.rs:548,577`), `X/🧬️schema/🧬️mutations/*`, `X/🧬️schema/📢️fault-notices/🦀️.rs`.
First step: prove that no load, validation or hash check requires a stored inverse.
Tests: fixture of 500 strokes of 200x200 on 4000x4000: envelope and archive bytes, save, reopen, undo, redo, pixels equal; `sharp` renders the expected image.
Effect: every pixel-changing stroke, fill and filter syncs; a session reaches about 3,000 strokes. Imports, flatten and merge stay as today.

**S1. Reopen bound.** `🗄️document-archive-load/🦀️.rs:50-58` record limit from bytes; `FS/🦀️.rs` rewrite instead of append when an archive supersedes one.
Tests: fixture of 10,000 edits saves and reopens; event file stays proportional to the newest archive. Oracle: TypeScript reader of the frames.

**S2. Format.** New `P/🧱️tiles/` (schema leaves, Rust, TypeScript, codec, canonicalisation, walk, deflate wrapper).
Tests: fixtures of blank, uniform, sparse, odd-sized and 8192x6144 images with expected blobs and roots; `@noble/hashes` for hashes, `node:zlib` inflates the wrapper, `sharp` supplies and compares pixels. Time hashing and deflate.

**S3a.** `FileBlobStore` moves to temp, sync, rename, shards and batch (`M/🏃️run/📡️channel-ports/🦀️.rs`, `M/🏃️run/🗃️space-bundle/🦀️.rs`, folder endpoint). Tests: fault injection between blob and log; oracle reads files with `@noble/hashes`.
**S3b.** `M/🏪️store/👷️worker/🧱️blob-cache/🟦️.ts` pinned and cache stores; dev route `M/🧑‍💻dev/🔌️vite-plugins/🫧️blob-vite-plugin/🟦️.ts`. Tests: eviction never takes pinned; `fake-indexeddb` (new dev dependency).
**S3c.** `H/🗿️artifact-authority/🧱️chunk-cas/` kind `Blob`, all five backends, quota. Tests: corpus per backend, wrong hash refused, other space sees nothing.

**S4.** `R/🔗️causal`, `R/📡️wire`, `R/🔖️sync-protocol`, TypeScript and schema leaves; actor `M/🏪️store/🔄️sync/🖥️native/🎭️actor/*`; worker `📮️hub-outbox`, new blob transfer beside `📤️original-upload`; `H/🏗️bootstrap/🔌️document-socket/`; `codec.wit`. No producer yet, so behaviour is unchanged.
Tests: fixture script of query, put, cut, resume, submit, refusal; two-client convergence; TypeScript decodes Rust frames byte for byte.

**S5.** New `P/🪄️materialize/`: layer values, fold rules, resumable job, bounded cache, host blob interface (`blob-load`/`blob-write` behind it in the plugin). Uses the existing brush, filter, geometry and fill kernels on tile windows; no store, replay or hub codec change.
Tests: fixture of a chain with expected ids and roots, computed by the TypeScript whole-image kernels; synthetic 2 GiB document under an asserted memory ceiling; empty and full cache give the same root; cancel at every step; a blob that never arrives.

**S5b.** `P/✍️editing`: `sqrt` for `hypot`, first-party `pow` (Rust and TypeScript); flood selection that keeps state per tile, moved there from the materializer; resize of a window given the full extents (today `filtered_color` reads absolute source positions, so it needs the whole image); extent checks of the window kernels against the tiled limit. Tests: 256-value tone tables, diagonal stroke corpus, tiled equals whole image.

**S6 and S7.** Raster only: the pixels of a raster asset are inline on the asset record and the app declares no child slot, and no other crate reads them, so `stdio.semio.image` stays as it is and io converts at import and export. The exact file list, order and crates are in `notes-missing-tiles-2026-12-22.md`, section "Switch plan". S4 splits into S4a (native folder writes blobs before the log) and S4b (hub).

**S8a.** Row-streaming PNG and JPEG decoders into tiles; binary chunks in staging and both shells; raise limits. Tests: 50 MP fixture generated by `sharp`, peak allocation assertion, cancel.
**S8b.** `CompositeInput` sources become tile accessors (`P/🧩️compositing/*`), export and flatten use them. Tests: tiled equals contiguous equals `sharp`.
**S8c.** Scene manifest sends references; the Paint2d host fetches tiles with the content request pattern, viewport first, mips. Tests: upload counts per dab, `sharp` pixel check.

**S9.** `CausalPayload` = inline or blob; store resolves before the plugin sees it. Tests: 131,072-point stroke syncs, saves, reopens.
**S10.** Section 7. Tests: 20,000 edits, reopen reads one segment, undo across a seal equals full replay.
**S11.** Cleanup action, quota notices in EN and DE. Tests: everything reachable by undo survives; property test against a naive reachability set.

## 12. Verified and assumed

**Read in source** (not compiled or run): every file and line in sections 1, 7 and 11; the pixel field; the blob trait and both implementations; the folder log appending whole archives; the record counting per edit; hub socket command path; CAS constants and port; payload GC tracing only `CasRef`; 64 KiB guest ceiling; 512 MiB guest; side limit 16,384.

**Taken from the notes** (not re-checked): the dirty-rectangle arithmetic; the over-size drop in the native actor; no path applies `Edit.inverse` to a raster document; import peak figures of today; export limits.

**Assumed, to check first in the named slice:**
- No validation, revision digest or peer requires the stored inverse bytes (S0). Recomputing replay must give the same digest on every replica.
- The hub db accepts an envelope with an empty inverse (S0; history transitions already build one, `M/🏪️store/🧵️operation-wire/📜️history/✉️envelope/🦀️.rs:23`).
- The text compaction in `FS/🦀️.rs` can drop superseded archive events without breaking `expected` checks (S1).
- BLAKE3 and deflate costs (S2).
- Every codec that must stream can be made to (S8a); progressive JPEG cannot.
- `ArtifactCasObjectKey` can take a BLAKE3 digest for a new kind without weakening existing fences (S3c).
- The browser outbox survives a reload. If it does not, pinned blobs alone do not save an unacknowledged edit there (S3b).
- Spatial work of a recompute after concurrent edits on one layer is acceptable (S7).
- The plugin guest can load and write blobs (host imports in `codec.wit`, S4a).
- The hub codec accepts a `Derived` value: it only folds, it never materializes (S4, S7).

## 13. Biggest risk

`Derived` values. Folding is safe by construction, but every reader of pixels has to handle "pending", and a layer that was edited concurrently stays `Derived` in the snapshot until it is edited again. Measure materialization time per tile with the S5 crate before S6 starts.

## 14. Decisions for the coordinator

1. S0 changes a shared store contract (inverses may be absent from the log and wire). Recommended: yes, do it now.
2. S7 changes every raster asset key and all raster image fixtures, and needs a window with no other work on raster. Recommended: a raster-only asset type; the shared stdio image snapshot stays unchanged.
3. No automatic blob deletion in version 1. Recommended: accept the growth.
4. Two new dev dependencies for oracles (`@noble/hashes`, `fake-indexeddb`).
