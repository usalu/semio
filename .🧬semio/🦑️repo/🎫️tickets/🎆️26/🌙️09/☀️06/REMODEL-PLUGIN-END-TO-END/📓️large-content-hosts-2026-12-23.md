# Large content, host side (2026-12-23)

Read in source. Nothing built or run for this plan. `M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `E` = `M/📺️renderer/🧑‍🎨engine/🧱️elements`.

## What exists

| Part | State |
| --- | --- |
| blob effects `blob-write`/`blob-load`, one blob of at most 65,536 bytes of any content | served: React (`E/🔌️PluginRuntime/…/guest-blob-effect.ts`, IndexedDB), native wgpu (`BlobFolder`). Address = BLAKE3 hex |
| browser store `M/🏪️store/👷️worker/🧱️blob-cache` | pinned and LRU cache, verified, `storage.full` (en/de); no collection of pinned blobs |
| native folder `🫙️blob-folder` | staging, copied into `<folder>/.semio/blobs` before the log names a blob; no collection |
| envelope `references`, hub admission, blob frames `Query/Put/Get`, hub CAS with 4 GiB space quota and read/write grant | images only; never deletes |
| client upload and fetch (`🫧️blob-transfer`) | being written by the RASTER ticket on another machine, arriving by sync. Theirs |
| paged blobs (`📦️blob/📄️pages`, `📦️portable` closure) | an older second mechanism; the portable container has no caller and no test |

## What is missing

1. Byte files as trees of blobs and their reference: guest agent `aa9046596b1498837` (format in the RASTER note).
2. Upload, fetch and hub admission of `b` entries (ownership asked in the RASTER note).
3. **The list of blobs of a document.** The spr history persists no `references`, the React shell sends `localDocumentArchive` without them, and only the guest store can decode payloads. Archive download, reopen elsewhere and any collection need it.
4. A container that carries document archive and blobs; a readable message for a missing blob.
5. Collection with grace.

Media type needs no change: a chunk has none; the reference value `{root, byteSize, mediaType}` carries it. Arbitrary bytes already pass `blob-write` (one chunk per effect).

## Proposed: the document's references (specification, not implemented)

The store answers `references` = union of `Mutation::references()` of every forward and inverse of every retained edit, and of the snapshot and checkpoints (`stored_references()` on the snapshot; remodel has the function). It travels as `references: Vec<line>` (lines of at most 8,192 bytes) on `DocumentArchivePack` and on `localDocumentArchive`. App channel change: one step after the acceptance cut, together with every other channel change of this plan.

## Protocol client and hub (existing frames, one socket per document)

- `Query{request, hashes≤1024}` -> `Missing{request, hashes}`; `Put{hash, encoding, bytes≤65536}` -> `Ack` | `Refused{hash, code}`; `Get{hashes≤64}` -> `Data` | `Absent` | `Refused`.
- Upload order (decided): announce references (root, size, media type), send the edit, upload the blobs. The hub admits it for a sender with upload rights, records pending blobs with their uploader, answers readers "pending", limits announced-but-missing bytes per user and space, and after a deadline (24 h) readers see "missing, uploaded by … not finished". The uploader keeps the blobs pinned until the hub confirms every root. Today's hub still refuses; proposal is in the RASTER note.
- Resume: content addressed, so after a reconnect `Query` again and send what is missing.
- Permission from the socket grant; hash checked by the hub on every `Put`; size follows from `byteSize`.

## Archive container

`SEMIOAP1 | u64 archive bytes | canonical archive | per blob: u32 length, bytes` in the walk order of the references (root before children, each blob once). The reader derives every expected address from the references of the canonical archive, so an extra, missing or changed blob is refused. The canonical archive keeps its 16 MiB limit; blobs are outside it.

## Installation order (each step compiles)

1. Byte closure walker with fixture and tests (new folder; children function injected).
2. Portable container over that walker (replaces the paged closure, `📦️pages/closure.ts` removed).
3. `collect` in the browser store: mark, grace, delete; only holders the caller declares collectable.
4. After guest types: hub admission of `b`; closure with `byte_links`.
5. After `🫧️blob-transfer` arrives: laws upload/resume/wrong hash/permission/two clients against its interface.
6. After the acceptance cut: the references list (section above), then download/reopen in the shell and the collection caller.

Steps 1–3 have no shell caller before step 6.

## Results (2026-12-23, 03:25)

Done, TypeScript only, no shell caller yet (needs the references list):

| Step | Files under `M/` |
| --- | --- |
| closure walk (verified, progress, cancel, en/de faults) and byte tree adapter over the guest side's `byteLinks` | `🏪️store/📦️blob/🌳️closure/{🟦️.ts,🧱️bytes/🟦️.ts,🧪️tests}` |
| portable archive: canonical archive (16 MiB limit) followed by the blobs; missing, changed, cut off and extra content refused | `📡️spr/🧵️channel/📦️archive/📦️portable/{🟦️.ts,🧬️schema,🧪️tests}`; paged `📦️pages/closure.ts` removed |
| browser store `collect`: mark, grace, delete; only holders the caller declares collectable | `🏪️store/👷️worker/🧱️blob-cache/{🗄️store,🧬️schema,🧪️tests/♻️collection}` |

Tests run with Bun 1.4.2: closure, portable (60 MB in 30 files, save, reopen, re-download byte-identical), collection, existing blob store: 37 pass; byte tree closure: 2 pass. The portable test needs the wire-contracts limit, and `@semio-tech/framework/wire-contracts` does not load at the moment (missing `📡️replication/…/🫧️blob/🟦️.ts`, not ours), so that run replaced the module with its one constant by a preload. `tsc` over the new and changed files reports only those two missing-module errors. The new test files are in no Nx target. Nothing native or in the hub was changed or built.

Not done: upload, resume, wrong hash, permission and two-client laws (need `🫧️blob-transfer`); hub pending records, limits and deadline (needs the announcement on the wire); references list on the document archive (one channel step after the cut); shell download, reopen and collection caller; collection in the native folder and on the hub (neither deletes anything today).

Today's hub reads images only from the envelope, so it would admit an edit naming byte files without any check or pending record (by reading, after the guest side's change that keeps `image_references()` images only).
