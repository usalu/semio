# 🫧️ Byte channel for images (2026-12-28)

## 🔎️ The path of one view image today (by reading `~/.l/raster/second`)

| # | Step | Code | Work |
|---|---|---|---|
| 1 | Decoded pixels → PNG | raster `🚪️io/🎞️scene-projection` `encoded_image` → `raster_view_asset` | encode (0.54 s native, 2000×2000) |
| 2 | PNG → base64 `String` → quoted copy `Arc<str>` | same | two passes, one extra copy |
| 3 | Content address of that text; stored, shared | `🔌️plugin/🪟️window` `SceneContent::insert` | one hash pass |
| 4 | Assets lane names it by reference | scene projection `assets_lane` | small |
| 5 | Page asks: at most 96 references / 768 KiB per request, as window state | page `🚚️surface-scene-lanes/🧊️content` `batch`, `ShellHelpers/🌳️tree-windows` `setFormPage` | **one render turn per batch** |
| 6 | Program copies the text into UI text leaves of a carrier node | `🪟️window` `content_carrier`, `paged_text_carrier` | copy |
| 7 | UI patch encoded, lifted out of program memory, posted to the page, acknowledged | reactor turn, shard worker | copies and a structured clone |
| 8 | Page joins the pieces and writes them back into the assets JSON as `data` | `ui-contract` `window-resource` content store, `🖌️Paint2dHost/🖼️images` | two string copies |
| 9 | JSON parse, `atob`, decode, upload | `Paint2dImageLedger` → `uploadRasterImageKey` | three passes |

**Where 5.4 MB/s come from:** step 5–7. About 256 KiB of text arrived per turn in the measured import, one turn every
≈ 47 ms (14 messages of 266 KB in 0.6–0.8 s). Byte copies and base64 are two orders of magnitude faster than that; the
limit is **one round trip through rendering per batch**.

**The five 16 MB moves** after an import are not this path (they are raw pixels, not the view PNG): in the recorded
messages three go from the guest's worker to the page inside turn results and two more cross between page and another
worker. Which shell code sends each is **not traced**.

An unchanged layer is already not sent again: the page keeps content by reference. An edit changes one reference.

## 🧭️ Design

- The view tree keeps only a reference: `{root, byteSize, format, width, height, region?}` (`region` is the later tile).
- Program → page: the worker reads pieces of 1 MiB out of program memory (one typed-array copy each) and posts each
  buffer by transfer. The page holds content by address in a `ContentShelf` within the grant; what is shown stays.
  `format: "rgba8"` needs no encode and no decode, only the texture upload.
- Page → program (import): the same pieces in order into an intake that reserved the whole length under the grant; the
  import command then names the reference. No base64, no 4 KiB command pages for the picture.
- Cancel is heard between pieces; failures are `content.missing`, `content.piece`, `content.budget`.
- The existing blob door (`blob-write`/`blob-load`, `blob-custody`) was **not** reused: it pins persisted blobs in the
  browser store, holds at most 64 KiB per call and answers through turns, which is the round trip to be removed.

## 📦️ Written (in `second`)

`🖱️ui/🧬️contract/🚚️window-resource/🫧️byte-channel/`: schema, fixtures, `🟦️.ts` (`readContent`, `sendContent`,
`transferablePiece`, `ContentShelf`; 7 tests pass), `🦀️.rs` (`ByteContent`, `ByteIntake`; not compiled; a
`serde_json` dev-dependency added to the crate).

## ⏳️ Not written yet: the channel is not connected, images still travel as before

1. `reactor.wit`: `read-content(address, offset, limit) -> option<list<u8>>`, `begin-content(address, bytes)`,
   `write-content(address, offset, list<u8>)`; the plugin macro and WIT bridge over `ByteContent`/`ByteIntake`.
2. Browser shard worker: the two message kinds, buffers in the transfer list; the same for the wgpu web target.
3. Raster scene projection: reference plus `rgba8` instead of PNG base64 `data`.
4. `Paint2dHost` (and the wgpu host): fetch by reference through the shelf, upload raw pixels.
5. `picturePreviewV1` / `import-png-file`: send the file through `sendContent`, the command carries the reference.
6. Then delete: the text content lane for images, base64 `data` in the assets lane, base64 picture import. Command pages
   stay for commands and document archives until those move too.

## ⏱️ Times for a 2000×2000 picture

| | Today (chain 8) | Expected with the channel | Measured so far |
|---|---|---|---|
| Program → texture | 3.3 s | < 50 ms (transfer and upload) | 16 MB in 1 MiB transferred pieces between two Node threads: 2.4 ms (base64 once: 7.4 ms) |
| File → program memory | 3.3–3.9 s | < 20 ms | same figure; not measured in a browser |

The 16 MB moves are traced since: see `import-speed-2026-12-28.md`, last section (six messages; partly inferred).

## Decided since: the name of an image, and the split

One name per image: the blob store's reference of the stored bytes, `{root, byteSize}` (`📡️replication/🎮️mutation/🧱️byte-reference`:
BLAKE3 up to 65 536 bytes, above that the root of a tree of 64 KiB chunks). Reference, save, sync, byte channel and page
cache use it; the channel's schema, TypeScript and test do so now (7 pass). Not the flat `blake3:` selector of
`🗄️document-originals` and not the hub's `/blobs` route for large files (both flat BLAKE3). A fingerprint of decoded
pixels stays internal. a3df owns what is saved, listed and kept; a5124 owns how bytes travel. The program must hand the
reference back when it stores a picked file, so the intake has to build the tree while it takes the pieces.

## Step 1, prepared, not applied (`byte-channel-steps/`)

`python3 step1a.py <tree root>` adds `read-content` (WIT, bridge, macro, mounts, scale fixture); compile. Then
`python3 step1b.py <tree root>` adds `begin-content` and `write-content`; compile. Each was applied to copies of the
files of `second` and parsed; neither is compiled. The scripts refuse a root outside `~/.l/raster`.

## Order of work (coordinator, 2026-12-28)

1. `second` compiles. 2. `step1a.py`, compile and tests. 3. `step1b.py`, compile and tests. 4. The raster operation
change (the image's `{root, byteSize}` instead of pixels; schema, fixtures, Rust, TypeScript; a5124 writes, a3df reviews
what is saved, listed and kept), compile and tests. a3df moves document originals and the hub blob route to
`{root, byteSize}`; a common switch-over is proposed to a3df (theirs first). A fault from relink 6 in merge, layers or
painting comes before all of this.

For the operation script (from a3df): after the originals switch, `args.original` of a picture import is the reference
line `<64 hex root>:<bytes>b`, parsed by `StoredReference::parse` / `parseStoredReferenceLine`; `DocumentOriginalOpen`
carries `expected_size`; the intake builds the tree with `ByteTreeWriter`. TypeScript has `writeByteFile(byteSize, read,
store)` (pull) and `byteReferenceOf(bytes)`.
