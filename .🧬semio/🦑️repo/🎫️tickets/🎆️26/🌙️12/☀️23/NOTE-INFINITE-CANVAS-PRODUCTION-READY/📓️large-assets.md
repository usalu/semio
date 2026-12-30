# Large assets: one design for note and PDF (25 Dec, for review, nothing staged)

## Proposal
Bytes never enter the operation log. They go into the content-addressed blob store as parts, and ONE ordinary operation records a manifest. That operation is the "closing operation": before it, nothing is visible.

This replaces the agreed "several atomic groups carry the parts". Reason: requirement 5 (deleted content really removable) and atomic groups conflict, because parts inside groups are history. Undo, delete, dedup and the row limits all become trivial with references.

```
AssetManifest { mediaType, name, blob: PagedBlobReference { version, size, pages, root } }
create-asset { key, manifest }      delete-asset { key }   inverse: create-asset { key, manifest }
```

### One part format: the existing paged blob (decided)
`🏪️store/📦️blob/📄️pages` is already what this needs and is used by archive and raster: 64 KiB pages, each a blake3-addressed blob that names the next page's hash, one `root` that commits to every byte, up to 256 MiB, pages written before the reference is returned. So a separate part list and whole-file checksum are dropped: `root` is both, and there is never a second format.
Cost accepted: the chain is written from the end (the source must allow random reads, a picked file does) and read in order, so a cold download of 25 MiB is about 400 sequential requests. If hub latency makes that too slow, the format is revised once for all its users (for example an index page listing page hashes), not forked.

## What exists and is reused
| Piece | Where | Gap |
|---|---|---|
| Paged blob format and HTTP page store | `🏪️store/📦️blob/📄️pages` | none for the format; its store has no delete |
| `BlobRef { hash, size, mediaType }` | `🧬️schema/🗿️artifact-reference/📦️blob` | superseded for assets by `PagedBlobReference` |
| Durable browser blob store (IndexedDB behind `/semio-blob`) | `🏪️store/👷️worker/📁️folder/🌐️browser/🟦️.ts:126` | bug: stores bytes under the caller's hash without checking it, and names them by SHA-256 when none is given (lines 120-131); no delete |
| Dev server `/semio-blob`; hub `PUT/GET/HEAD /blobs/{hash}` (verifies blake3) | `🧑‍💻dev/🔌️vite-plugins/🫧️blob-vite-plugin`, `🖥️server/🔨️modules/📡️gateway` | no delete, no list |
| `BlobStore` trait, file and memory stores | `🖥️server/🔨️modules/🗄️storage`, `🏃️run/📡️channel-ports` | no delete |
| `blob-custody` paged protocol (open, verify, read, begin-write, write, commit; lease per actor) | `🔌️plugin/🧬️schema/📜️blob-custody.wit` | no host implementation found in TS |
| `NaturalBlobIngest` (two passes, transactional sink) | `📥️original-media/📦️blob-ingest.rs` | native/guest route; not needed for the browser path |
| `🧱️blob-cache` (LRU, 512 MiB) | store worker | a cache only; never the sole copy |
Bootstrap chunks (4 KiB wire paging) and original-media atomic groups (2 MiB) are transports, not stores; neither is used.

## Flow
0. **Store rule** (step A): every store computes blake3 of the bytes it is given and refuses a different name; SHA-256 naming is removed.
1. **Pick, drop, paste** (shell, TypeScript): `writePagedBlob` into the local store, then dispatch `insertAsset { manifest, width, height }`. The command is a few KB. No data URL, no guest memory, nothing recompressed: raw bytes, exact length.
2. **Guest**: validates the manifest (length = sum of parts, part count bound), emits `create-asset` plus the block in one edit. It refuses if the host reports a missing part.
3. **Render**: the canvas host resolves a manifest to an object URL from the local store, else from the hub; placeholder until all parts verify. A second user sees nothing or the whole picture.
4. **Share**: the sync worker uploads an operation's parts to the hub BEFORE forwarding the operation (local-first: the author sees it at once). The hub refuses a `create-asset` whose parts it does not hold.
5. **Read back** (PDF/PNG/self-contained export, PDF Insert Image): through `blob-custody` `read` pages, never one block.

## The required behaviours
- **Undo**: one step, the operation. Parts stay as unreferenced content; redo needs no upload.
- **Delete**: inverse holds the manifest only.
- **Copies, copy and paste between notes**: the clipboard carries the manifest; same hash, stored once. Another origin or hub: the clipboard also offers the bytes; paste re-uploads.
- **Self-contained export**: the export writes the bytes inline; import splits them again.
- **Reload during upload**: nothing is in the log, so the document is unchanged; pages already stored are skipped on retry. The browser cannot reopen a picked file, so the user picks it again.
- **Second tab**: shares the local store; sees the operation only when it is published.
- **Reload after**: the log replays manifests; bytes come from the local store. `semio.backbone` holds no asset bytes.
- **Progress, cancel**: per part in the shell; cancel before `insertAsset` leaves only unreferenced parts.
- **Collection** (ships with the first version): mark and sweep; a root is every manifest in (1) every document the store holds, open or closed, including its whole history and undo/redo stacks, and (2) the clipboard payload this store last wrote. Unreferenced pages older than 24 h are deleted (the age protects running uploads). Browser and hub each sweep their own store. A sweep that cannot read one document deletes nothing.
- **Redaction** (implemented right after the first version): an explicit purge deletes the pages even though history names them, in the durable store, in the 512 MiB `🧱️blob-cache` and on the hub. History, undo and redo stay valid and show "content removed"; a purge cannot be undone. Parts shared with another document survive unless that document is purged too (dedup is per store).
- **Any file type**: the manifest is type-agnostic; non-pictures render as the file card.

## What the user sees
| Case | English | German |
|---|---|---|
| Page missing, still being fetched | Loading file… | Datei wird geladen … |
| Page missing on every store | This file is not available. It may not have finished uploading. | Diese Datei ist nicht verfügbar. Vielleicht wurde das Hochladen nicht abgeschlossen. |
| Purged | This content was removed. | Dieser Inhalt wurde entfernt. |
| Storage full | The file was not added: there is not enough storage space. Free space and try again. | Die Datei wurde nicht eingefügt: Es ist nicht genug Speicherplatz vorhanden. Speicher freigeben und erneut versuchen. |
| Too large | The file was not added: it is larger than {limit} MB. | Die Datei wurde nicht eingefügt: Sie ist größer als {limit} MB. |
A missing or purged file keeps its block and name; export reports it as a loss. Storage full is detected while writing pages, before `insertAsset`, so the document never names bytes it does not have.

## Limits that result
No operation-log limit applies. Maximum file = a declared policy: 25 MiB now (PDF's later target), far below the format's 256 MiB; raising it is one constant. Real ceilings to verify before release: browser storage quota, the hub's configured body limit (>= 4 MiB per part), and decoding memory for very large pictures. PNGs that PDF wants as several streams are a PDF writer concern; the store keeps the source bytes.

## Files and effort
| Step | Files | Size (lines) |
|---|---|---|
| A. Manifest schema (JSON, Rust, TS), verify-on-write and blake3 in every store, delete/list in all blob stores and the cache | artifact-reference, folder backbone, vite plugin, server storage + gateway, channel ports | 500 |
| B. Shell ingest with progress/cancel, render resolution, sync uploads parts first, hub check | ShellHost, InkCanvasHost, store worker, gateway | 700 |
| C. Note: asset type becomes manifest, mutations, pickers, canvas, clipboard, export/import | note schema (6 representations), leaves, widgets, io | 900 |
| D. `blob-custody` host + guest reader (needed by export and PDF) | plugin host (TS, native), guest contract | 700 |
| E. Sweep and purge, with UI | store worker, hub, shell | 400 |
Tests: language-agnostic vectors for split/hash/manifest, a store conformance suite run by all blob stores (put, has, get, delete), third-party blake3 as oracle, browser journey with a 20 MiB file, two tabs, reload mid-upload.

Effort: about 3,200 lines; my own writing time is on the order of 30 minutes, and the gated builds and browser runs will dominate (no basis to estimate them). Order A, B, C, D, E; PDF can start after A+D. None of it is needed for the release: the browser keeps shrinking pictures.

## Decisions
1. Decided: blob references instead of atomic groups.
2. Decided: all assets move to manifests.
3. Decided: sweep with the first version, purge directly after. All of it lands after the first note release.
