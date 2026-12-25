# 🧱️ Models of tens of megabytes in Shooting (design, 2026-12-23, 18:10)

Design, updated 2026-12-24 with the browser route of section 7, which is built. "Read" means read in source, not run.

## 1. Where the limits come from (read)

| Limit | Value | Where |
| --- | --- | --- |
| Picker and drop | 2 MiB | `SHOOTING_ASSET_FILE_BYTES`, `✏️editor/🎮️commands/📦️asset` |
| Import staging | 4 MiB | `IMPORT_STAGING_MAXIMUM_BYTES`, kernel |
| Import job input | 4 MiB + 4 KiB | `SHOOTING_FILE_IMPORT_RAW_BYTES`, `✏️editor/🧵️retained-commands` |
| Command wire | 8 MiB | `📡️replication/📡️wire/🎮️command/📥️ingress` |
| **One synced operation, forward and inverse together** | **262,144 bytes** | `DOCUMENT_BACKBONE_BATCH_MAXIMUM_PAYLOAD_BYTES`, `📡️replication/🚪️io/💾️binary/🔗️causal` |
| One synced edit | 1 MiB | `DOCUMENT_BACKBONE_BATCH_MAXIMUM_BYTES`, same file |
| Archive on reopen | 16 MiB | `📡️spr/🧵️channel/📦️archive/🧬️schema` |
| Native WGPU asset response | 16 MiB | `♾️infinite/🌍️world/🧱️scene/📡️asset-io` |

The tightest limit is not the 2 MiB of the picker. The file is a base64 data URL inside `CreateAsset`, so an import above **193,512 bytes** cannot sync. Shooting's mutations are not declared `sync_bounded`, so the store accepts the edit locally and the sender refuses it later. Replacing a model is tighter, because the inverse carries the old file too.

Raising the 2 MiB would therefore only produce more documents that stay on one machine.

## 2. Decision

A model is an immutable file outside the log. The document holds a reference. The format is the framework's byte file (`🧱️byte-reference` in `📡️replication/🎮️mutation`); it replaces the manifest of our own that stood here before.

```
ShootingAsset.url  ->  ShootingAsset.source = Url(string) | File(BlobReference)
BlobReference      = { root, byteSize, mediaType }     exists: Rust, TypeScript, JSON schema
chunk              = 65,536 bytes, the last one shorter
node               = up to 2,048 raw 32-byte addresses
root               = the only chunk, else BLAKE3 of the top node
```

- A 40,000,000 byte model is 611 chunks and one node. One node covers 128 MiB; that is the import limit proposed for Shooting. The format allows 1 GiB.
- Creating or replacing an asset stays an ordinary event of a few hundred bytes. Equal files are stored once.
- The file is never inside a command, an event, a snapshot or the archive.

Not chosen: a chain of events holding the pieces (they stay in every log, replay and archive); a larger operation limit (a shared bound, and the 16 MiB archive is next).

## 3. What the tree covers (updated 2026-12-23, evening)

`M` = `🧰️framework/🛍️products/💻️os/🔨️modules`, `ST` = `M/🏪️store`.

| Point | State | Evidence |
| --- | --- | --- |
| 1. File reference | **Covered** | `StoredReference` = `Image` or `Bytes`; line `<root>:<bytes>b` |
| 2. File blobs in the walk, TypeScript | **Covered, tested** | `🔗️stored-link/🟦️.ts`; browser upload, download and folder writer walk files and images alike. Fixture `ST/🔄️sync/🫧️blob-transfer/🧪️tests/🧫️fixtures/🧱️byte-files`, a 40 MB file of 612 distinct blobs reaches the hub and a second device over a lost socket |
| 2. File blobs in the walk, Rust | **Written, not in the tree, not compiled** | `large-model-rust-patch.py` in this ticket: sync transfer, native actor, folder persistence, hub admission |
| 3. Blobs of a document that is opened, native | **Written, not compiled** | the same patch: `fetch_images(&events)` after the hub bootstrap |
| 3. Blobs of a document that is opened, browser | **Open** | The browser does not decode the history and nothing produces archive `references` lines, so it fetches a file only when something reads it |
| 4. Mailbox per app instance, waiting streams | **Mailbox tested, the rest in the patch, not compiled** | `🫙️blob-port` in the tree (9 tests pass); the reactor driver and waiting streams are in `large-model-rust-patch.py` |
| 5. Renderer loads a model by reference, React | **Covered, tested** | URL `semio-blob:<line>`; `🌐️World3dHost/🫙️byte-file-source`; `GlbInstanceMesh` resolves it. No "loading n of m" display yet, and not seen in a running app |
| 5. Native WGPU | **Open** | still 16 MiB and `data:`/`http:` only |
| 5. Shot export (SVG, PNG) by reference, React | **Built (2026-12-24)** | `renderIconRequest` resolves `semio-blob:` through `pageByteFileSources.load` |
| Browser import by reference, no hub | **Built (2026-12-24), section 7** | host writes the file; no guest mailbox, no Rust patch |

The Rust patch waits until the running Shooting builds are through. Until it is applied and proven, a file reference written by Rust is still lost without an error, so **Shooting must not write one**.

### What the other new parts do

| Part | What it is | Helps a large model? |
| --- | --- | --- |
| `🫥️payload-reference`, `🫥️payload-transfer`, `🫥️actor-payloads` | A batch over 262,144 bytes sends its payloads as blobs over HTTP | **No.** One operation still holds at most 262,144 bytes, forward and inverse together, and the store still refuses above 258,048. The 193,512 byte limit stands |
| `📦️blob/🌳️closure` | Walks and checks all blobs of a document | Later, for archives and copying |
| `🧱️blob-cache` with collection | Browser store that can delete unreferenced blobs | Yes, but see open point 6 |
| `semio-framework-blob-port` (`BlobMailbox`) | Mailbox between a job and the instance that owns the host | **Yes, this is the one Shooting uses.** Nothing drives it yet |
| `M/🔌️plugin/🌐host/🫙️blob-port` (`BlobTransfer`) | Older port, one blob at a time | Not needed. `🌐host/🦀️.rs` does not mount it |

## 4. How Shooting imports a model above 193,512 bytes

The route for picked files already exists and BIM uses it for BCF files (`📥️import-issues`): the host sends 65,536 byte pages, up to 512 MiB, with progress and cancel, and nothing travels as text inside a command.

| Step | Call |
| --- | --- |
| 1. Declare the actions | `const FILE_ACTIONS: &[FileActionSpec]` with `importAsset` and `replaceAsset`: accept `.glb`, media type `model/gltf-binary`, maximum 134,217,728 |
| 2. Open the picker | `Effect::RequestFileOpen { read_as: None, max_file_bytes: Some(134_217_728), .. }` instead of `read_as: "dataUrl"` |
| 3. Receive the file | `ArtifactEditor::file_action_stream(action, args, snapshot)` returns a `NaturalFileStream<Vec<ShootingMutation>>` |
| 4. Each page | `push(chunk)`: check the 12 byte GLB header on the first one, then `BlobFileWrite::push(&mailbox, chunk)` |
| 5. After the last page | first `finish()`: `BlobFileWrite::finish(&mailbox)` gives `BlobWritten { file }` |
| 6. Wait for storage | later `finish()` calls: `BlobWritten::receipt(&mailbox, waiter)`. `Pending` answers `Ok(None)`, `Refused` answers an error with a notice in English and German |
| 7. Commit | `Stored`: `BlobReference::new(&file, "model/gltf-binary")`, then `CreateAsset` and `SetActiveAsset`, or the replacement |
| 8. Name the file | `MutationKind::references()` on both leaves returns `reference.stored()` |
| 9. Read it back | `BlobFileRead::new(&file)`, then `step(&mailbox, waiter, maximum)` until `Ready` or `Missing` |

- Below 193,512 bytes the same route is used, so there is one import and one format.
- `BlobImport` is not used: it wants each file whole in memory, and the pages arrive one by one.
- `NaturalBlobIngest` is not used: it hashes the file as one blob, which is not the root of a byte file.
- Cancel drops the stream. No event is written and only unreferenced blobs remain.
- `references()` names the new file only. My earlier version wanted the old one too, but the event does not contain it. Undo writes an event that names the old file itself.
- A drop uses the picker's effect, so it follows without a change of its own.

## 4a. What blocks it

| # | Missing | Where |
| --- | --- | --- |
| 1 | Upload, download, folder writers and hub admission walk `StoredReference::Bytes` with `byte_links` | `ST/🔄️sync/🫧️blob-transfer`, `ST/👷️worker/🫧️blob-transfer` and `📁️folder/🫧️images`, native `🫧️actor-blobs` and folder persistence, `🌎️hub/…/🔌️document-socket/🫧️blob` |
| 2 | Something owns a `BlobMailbox` per app instance and runs `BlobDriver::turn` with `Host::blob_write` and `Host::blob_load` | `M/🔌️plugin` |
| 3 | A `NaturalFileStream` can reach that mailbox. Entering `BlobScope` around `push` and `finish` would do | `M/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts` |
| 4 | A stream can say "waiting" and slow the pages down. Now `finish()` is called again at once until the turn ends, and `push` cannot refuse a page, so a fast file piles up in the mailbox | same file |
| 5 | Opening a document fetches the files it names | point 3 of section 3 |
| 6 | Collection in the browser store must keep files that only undo or another tab still needs. Not checked | `🧱️blob-cache` |
| 7 | The renderers load a model by reference. React hands a URL to `GLTFLoader`; native accepts `data:`, `http:` and `https:` and stops at 16 MiB (`WORLD_ASSET_RESPONSE_BYTE_CAPACITY`) | `🌐️World3dHost/🧩️glb-surface`, `🌐️native-asset-stream`, `📡️asset-io` |
| 8 | Copying a document, clipboard and archive export take the files along | not checked again |

1 to 4 are needed before anything can be imported this way, 5 and 7 before a second person sees the model.

## 4b. Shooting's work, once 1 to 4 are there

1. Schema first: `ShootingAsset.source` in `🔣️.json`, `.proto`, `.graphql`, Rust, TypeScript, text, binary and SQLite, with the examples rewritten by hand. `change-asset-url` becomes the change of the source.
2. Neutral fixture: sizes 1, 65,536, 65,537, 193,512, 193,513 and 40,000,000 bytes, with expected root, number of blobs and reference line, checked with `@noble/hashes`; plus create, replace, undo and delete with the line each must carry.
3. The stream of section 4 for `importAsset` and `replaceAsset`.
4. `references()` on the two leaves.
5. Placeholder box and "loading n of m" until the model is here (needs 7).
6. Remove the sync notice of section 5 and the 2 MiB limit.
7. One test in which two people on one hub exchange a 40 MB model.

**None of this is written.** The reference type and its walk look finished (TypeScript tests pass, both languages share one fixture), but steps 1 and 4 alone would produce documents whose model silently never arrives. A fixture without the import behind it would only repeat the tests `🧱️byte-reference` has already.

## 5. Built now

- An import or replacement that cannot sync says so, in English and German: the model is stored in this document but is too large to reach other people working on it. Before, nothing said so.
- It is a notice and not a refusal. Declaring the mutations `sync_bounded` would refuse most real models, which work locally today.
- Rule: `previous URL + new URL <= ARTIFACT_STORE_OPERATION_MAXIMUM_BYTES` (258,048). Fixture `🧪️tests/🧫️fixtures/🧫️model-sync-size`, checked against Node's base64 encoder.
- The 2 MiB limit is unchanged.

## 6. State at the pause (2026-12-23)

Work on step 2 stopped so that the plugin can be finished first. Nothing is committed.

### Changed files (all complete on their own)

| Area | Files |
| --- | --- |
| Replication, TypeScript | `🎮️mutation/🔗️stored-link/🟦️.ts` (new), `🧱️byte-reference/🟦️.ts` with test and fixture (`readByteFile`, `byteFileUrl`), `🖼️image-reference/🟦️.ts` |
| Store, TypeScript | `👷️worker/🫧️blob-transfer` (`🟦️.ts`, `🚚️document/🟦️.ts`, test), `👷️worker/📁️folder/🫧️images` (`🟦️.ts`, test), new fixture `🔄️sync/🫧️blob-transfer/🧪️tests/🧫️fixtures/🧱️byte-files` |
| Renderer | `🌐️World3dHost/🫙️byte-file-source` (new, with test), `🧩️glb-surface/🟦️.tsx` |
| Rust in the tree | `🧰️framework/🔨️modules/🫙️blob-port` (`🦀️.rs`, test): one mailbox per app instance, not yet used; 9 tests pass on a fleet machine |
| Ticket | this file, `byte-file-fixture.mjs`, `large-model-rust-patch.py` |

TypeScript tests of these pass. No repository typecheck was run, and the model loading was not seen in a running app.

### Left

1. When no Shooting build is running: `python3 <ticket>/large-model-rust-patch.py` from the repository root. It also creates `🔗️stored-link/🦀️.rs` and `⏲️tasks/🫙️blobs`. None of its Rust has been compiled. Its text matches may need refreshing if colleagues changed the files.
2. Compile and test on fleet machines: replication, sync blob transfer, byte reference, blob port, streamed decode, reactor tasks, native actor, hub.
3. Browser: fetch the files of a document when it is opened.
4. Shooting: paged import and replace (sections 4 and 4b).
5. Native WGPU and export load by reference; remove the 16 MiB limit. "Loading n of m" in the React renderer.
6. One 40 MB model: import, sync to a second replica, reopen.


## 7. Built 2026-12-24: browser route without the guest (replaces section 4 for the browser)

The host writes the file, the command carries only its URL. No framework Rust changes, so sections 3 points 2 to 4 and 4a points 1 to 4 are not needed for a single-device browser.

| Step | What happens | Where |
| --- | --- | --- |
| 1 | `importAsset` and `replaceAsset` declare a hidden argument `fileReferenceAbove` with maximum 193,512 | Shooting manifest |
| 2 | A picked or dropped file above it is cut into 65,536 byte chunks, 4 MiB in memory at a time, and pinned in the browser blob store under `byte-file:<uuid>`; progress and cancel are the transfer task's; cancel or failure releases the pins | `🛠️ShellHelpers/🗂️byte-file-import`, `writeByteFile` in `🧱️byte-reference` |
| 3 | The command receives `semio-blob:<root>:<bytes>b` as payload and stores it in `ShootingAsset.url` | unchanged command |
| 4 | Scene and shot export load it from the store | `🫙️byte-file-source`, `🧩️glb-surface`, `🖼️IconRenderHost/🚚️request` |
| 5 | The document (with the URL) persists in the browser data folder, the pins never expire | framework, unchanged |

Decisions:

- **Limit 128 MiB** (one node). Above it nothing changes in the format (1 GiB), but the GLB is parsed and drawn whole in one page; that memory has not been measured even at 128 MiB.
- **Up to 193,512 bytes the file stays a data URL**: it syncs, the mesh export reads it and native hosts see no change. This departs from section 4 ("one format").
- **The reference stands in `url`**, not in a new `source` field: no schema, codec or example changes. Section 4b step 1 stays open for the synced form.
- Remodel's mechanism (content as base64 ops in history) was not reused: an edit holds at most 64 MiB, forward and inverse together, so a 50 MB model does not fit.
- **Undo, redo, delete**: events carry only the URL; pins are never released after a successful import, so every history state finds its file. The store grows until the site data is cleared.
- **Not synced, said so**: `references()` is not declared, a by-reference import notifies in English and German that other people, other devices and a downloaded document do not get the file.

Open: native WGPU (picker reads up to 128 MiB as a data URL and then fails at import staging; loads stop at 16 MiB), "loading n of m" in the scene, the mesh export (`semio mesh`) has no geometry for a by-reference model and says so, garbage collection, sync (sections 3 and 4a).

### Verified 2026-12-24

Passed: `🧱️byte-reference` 8 (window writer against the fixture roots, `@noble/hashes` oracle), `🗂️byte-file-import` 3 (40,000,000 bytes: kept, progress, read by a new source over an IndexedDB double; cancel releases), `🫙️byte-file-source` 2, model sync size 6, host file-open effects 15, shot render request 2. A plain `tsc` over the changed TypeScript files reports nothing in them; `repo typecheck` did not finish (a generated input timed out). The changed Rust parses (`rustc -Z parse-crate-root-only`), it was not compiled or tested. Not seen in a running browser.

