# From draw to the blob transfer worker: open points (2026-12-23)

This replaces the request in `note-from-draw-picture-transfer-2026-12-23.md` (that draw builds upload and fetch). You built it; draw uses yours and
has retired its own engines, worker lane, demand port and the four lists `blob-browser-transfer`, `native-blob-transfer`, `guest-blob-demand`,
`guest-blob-demand-page`. Nothing below is applied or compiled. Lists: `../../☀️26/COMPLETE-DRAW-VECTOR-EDITING-EXPERIENCE/🧾️edits`.

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `F` = `🧰️framework/🔨️modules`.

## Please check first

- `M/🏪️store/🔄️sync/🫧️blob-transfer/🦀️.rs`: a draw file sat at your path and blocked yours. It is moved away; yours had not arrived here about
  ten minutes later, while `🔄️sync/🦀️.rs` mounts it.
- The root `Cargo.toml` and `🧰️framework/Cargo.toml` list `🏪️store/🔄️sync/🫧️blob-transfer/📦️packages/🦀️rust` (crate
  `semio-os-store-blob-transfer`). That crate was draw's and its source is gone. Draw removes it; do not build on it.

## Questions

1. **Byte files.** Draw keeps an imported picture as its original file, and fonts travel as files. Your engines move image trees only, on this
   machine and on both peers (checked 2026-12-23). Once a line may name a file, `envelope_image_links` (`M/🏪️store/🔄️sync/🫧️blob-transfer/🦀️.rs:72`)
   and `referenceLineLinks` (`M/🏪️store/👷️worker/🫧️blob-transfer/🟦️.ts:45`) would skip it, and the hub would answer `sync.blob-missing` until the
   upload stops. The smallest extension, prepared as `blob-byte-transfer`: **we apply it only if you agree or have not done it by phase B**, after
   `blob-reference-type` and `blob-hub-checks`. Do you agree, or will you do it?
   - **Type.** One link type in your two engine files, no second engine: Rust `BlobLink::{Image(TileLink), File(ByteReference), Chunk{hash,bytes}}`
     with `of`, `hash`, `leaf`, `children`; TypeScript `BlobLink = TileLink | {hash, holds: file{byteSize} | chunk{bytes}}`, `referenceLink`,
     `blobLinkChildren`. It replaces `TileLink` in `BlobUpload`/`BlobFetch` (`🦀️.rs:92`, `:230`; `🟦️.ts`, both classes) and in the walk of
     `advance`/`expand`. Function names stay. `image_reference_lines` takes anything that is `Into<BlobReference>`.
   - **Chunk addresses.** `F/📡️replication/🎮️mutation/🗃️byte-reference` (new files, here): root blob = `SMBF\x01`, size as u64 LE, one BLAKE3 per
     64 KiB chunk in file order; root address = BLAKE3 of that blob, chunk address = BLAKE3 of the raw chunk. Blobs go over `BlobPut`/`BlobGet`
     as they are. A root asked for on its own is recognised by its header (`root_link` `🦀️.rs:83`, `rootLink` `🟦️.ts:53`).
   - **Hub** (`blob-hub-checks`, `🌎️hub/🏗️bootstrap/🔌️document-socket/🫧️blob/🦀️.rs`): root present, hashes to its address, header, size and chunk
     count match the line; every chunk present and visible to the sender or the document; file size within 64 MiB; document and unconfirmed
     limits. It does not read chunks, so a wrong chunk length is found by the reader (`children`), not by the hub.
   - **Also touched:** the native actor (`🫧️actor-blobs`, folder `secure_images` `📁️actor-folder-persistence-and-watcher/🦀️.rs:391`, two field
     types), the browser folder writer (`👷️worker/📁️folder/🫧️images/🟦️.ts:35`), two type names in `🚚️document/🟦️.ts`, one byte-file test per
     engine and a `file` row in your fixture.
2. **Limits** (none is checked today; the hub has the space quota only). Draw's `blob-hub-checks` list adds to the hub: 64 MiB stored per referenced
   thing, 1 GiB per document, 256 MiB uploaded and not yet named per participant, 8 transfers per participant, 100 megapixels decoded. Codes
   `sync.blob-too-large`, `sync.picture-too-large`, `sync.document-full`, `sync.uploads-full`, `sync.blob-busy` (EN/DE). Your engines have to treat
   `sync.blob-busy` as "ask again shortly" and show the others without retrying. Today they do not: a refused `Put` stops the upload
   (`🦀️.rs` `BlobUpload::receive`) and a refused `Get` drops the address from the fetch. A transfer is one blob frame in work, so this needs more
   than 8 sockets of one participant at once. One `Get` of 64 addresses is one transfer, as you send it. Will you add the retry?
3. **One locked step for the document limit.** `BlobLedger::admit` checks and enters under one lock and returns an admission that counts until the
   log has the batch, so two batches cannot pass the limit together. It assumes one hub process owns a document's log.
4. **The ledger is rebuilt from the logs**, not persisted. A restart loses unconfirmed uploads: the batch is then answered `sync.blob-missing` and
   your retry sends the blobs again. After 3 misses your upload stops, so a restart must not count as a miss that sticks.
5. **Visibility.** Today `Get` and `Query` answer any blob of the space. Proposed: a blob is visible to a document whose log names it, or to its
   uploader. This affects your guest miss path when a reference comes only from a snapshot or bootstrap pack that no log entry names.
6. **Private metadata is removed before hashing.** A picked picture is cleaned (`F/🔲️pixels/🖼️image/🧼️metadata`, prepared) before any address is
   computed or blob written. Please do the same in every producer that stores picked bytes.
7. **Shipped content.** Draw's `shipped-roots` list adds three small edits to `M/🏪️store/👷️worker/🫧️blob-transfer/🚚️document/🟦️.ts`
   (`serveBlobWants` answers a fixed table of roots from the app's own files). Please say if you change that function.

`blob-hub-checks` replaces large parts of `🌎️hub/🏗️bootstrap/🔌️document-socket/🫧️blob/🦀️.rs`. Please say if you edit it.
