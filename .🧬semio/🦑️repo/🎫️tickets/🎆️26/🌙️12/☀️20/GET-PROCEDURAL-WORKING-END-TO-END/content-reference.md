# 🔗️ Content references (design, nothing built or run)

> **Replaced in part, 2026-12-23 21:20:** reference type, tree and guest port are those of `📡️replication/🎮️mutation/🧱️byte-reference` and `🫙️blob-port`; order is announce, edit, then blobs. See `coordination-1222.md`.

**A node holds `{hash,size,mediaType,name}`; bytes live in content-addressed blobs; no document, edit, history or command carries them.** One shape for 2D, 3D, inputs, outputs.

Paths: `F`=`🧰️framework/🔨️modules`, `O`=`🧰️framework/🛍️products/💻️os/🔨️modules`.

## Already there (reuse)
- Blob wire `F/📡️replication/📡️wire/🫧️blob`: Query/Put/Get, ≤64 KiB, `sync.blob-missing`. Upload/fetch/resume: `O/🏪️store/🔄️sync/🫧️blob-transfer`, `O/🏪️store/👷️worker/🫧️blob-transfer`, hub `🌎️hub/🏗️bootstrap/🔌️document-socket/🫧️blob`. **All walk image tile trees only.**
- Guest `blob-load`/`blob-write` (`O/🔌️plugin/🧬️schema/📜️effects.wit`), browser `…/🛰️runtime-singletons/guest-blob-effect.ts` (fetches what is missing), native `F/📁️filesystem/🫙️blob-folder` (`guest_read`, `take_wanted`).
- `BlobRef {hash,size,mediaType}` (`F/🧬️schema/🗿️artifact-reference/📦️blob`): the requested shape minus `name`.
- `F/📦️content`: `ContentReference`, chunk store, probe, en/de faults; but 256 KiB chunks (over the hub cap), image/font only, ≤64 MiB, no Rust package found. **Extend it; add no second module.**
- Not it: `F/🖱️ui/🧬️contract/🚚️window-resource` (UI text, ≤4 MiB); flow media ports and `import-media` (bytes in commands, ≤8 MiB).

## Schema (`F/📦️content/🧬️schema/🔣️.json` first, then Rust/TS)
`ContentReference` = object, no extra keys, all required: `hash` `^[0-9a-f]{64}$`; `size` 1…536870912; `mediaType` string; `name` string ≤255 bytes.
- Blob tree: 65 536 B leaves; an index blob is ≤2048 raw 32-byte child hashes. Depth follows from `size` (≤64 KiB none, ≤128 MiB one, else two). `hash` = root address.
- Every blob is verified against its address on read. The layout is deterministic, so `hash` identifies the bytes: **cache key = (hash, import options, decoder id, decoder version)**; `name` is not part of it. Today `node_hash` covers operator id and input only (`O/🧠️neural/⚙️engine/⏱️evaluation/🌊️wave`), so the version must be added; an engine change must re-import.
- `mediaType` picks the decoder: `model/step`, `model/stl`, `model/obj`, `image/vnd.dwg`, `image/png`…; 2D: `application/vnd.semio.draw-scene+jsonl`. Binary and text alike. An unknown type is a typed refusal.

## Flow of one import
1. `RequestFileOpen` (`F/🎠️kernel`) gains content delivery: the shell chunks the file into the blob store (progress, cancel, en/de) and dispatches the import action with the reference only.
2. **3D** references the source file. **2D**: the importer `blob-load`s the source leaf by leaf, parses resumably, `blob-write`s scene leaves and index as it goes; cancel leaves no edit.
3. **One edit** adds `Widget::InputContent {id, content}` plus the import/scene node and wire; one undo removes it. Unit override and weld tolerance are params of that node.
4. Its mutations declare `references()`. The envelope line gains `<hex>:<size>b` beside `<hex>:<W>x<H>`; upload, hub admission and fetch walk content trees too. Blobs go first; the hub refuses the edit until they are there.

## Read doors (components have no effects: the host feeds them)
- **In, any offset:** `evaluate` answers `need {hash, offset}` (STEP entity references, DWG); the host loads the leaf holding it through the index and calls `writeContent {hash, offset, bytes}`; the receipt says what is held. A decoder keeps a bounded page cache, or declares **whole-buffer** with a lower size limit, checked against `size` before the first page. Cancel = stop feeding + `evaluateCancel`, which releases the pages.
- **Out:** `readContent {hash, offset}` generalises 2D `readScene` (patch 14a) and returns the same reference shape. Ephemeral local-only: no upload, no envelope.
- **Output lifetime:** the producing component holds the bytes; the asking flow evaluation session is the only releaser, `releaseContent {hash, holder=(window,node,evaluation)}` → receipt `{releasedBytes, holdersLeft}`. Result replaced: release the old one after the new one is complete. Node deleted, document or window closed: release by holder prefix. Cancel: partial output goes at once. Instance closed or crashed: all gone; a reader gets `absent` and re-evaluates. Held content is never evicted; over budget is a typed refusal. Precedent: handle release in `generation3d-next/174`.
- **Scene chunks:** each 64 KiB leaf of a draw scene holds whole nodes (newline padding) in paint order plus the stack of open groups (transform, clip, opacity), so it paints as it arrives; a group layer composites when it closes. A node over one leaf starts on a leaf and spans several. 14a cuts pages by bytes, so its pages are not this.
- **State** (node and everything downstream is pending; never failed, never empty): loading “Loading {name}: {n} %” / „{name} wird geladen: {n} %“; unsynced “Waiting for {name} to sync” / „Warten auf die Synchronisierung von {name}“. Cancelled, damaged and unsupported have their own en/de text.

## Binary lane (decided; built and measured before step 4)
Extension requests are JSON text today (`InvokeExtension.request_json`), so bytes would cost base64. Add a raw-bytes invoke beside it (`DslValue::Bytes` exists): **in** ≤60 KiB payload per request (ceiling 64 KiB), several in flight; **out** ≤1 MiB per answer (ceiling 8 MiB), with an extension turn grant to match (14a keeps 16 KiB pages under today’s grant). Bytes go host ↔ component only; commands (flow quota 16 KiB) carry the reference and receipts.
100 MiB ≈ 1 707 calls in, 100 out; an 8.8 MB preview ≈ 9 (not 1 100). **Targets, unmeasured:** ≥20 MB/s each way (100 MB fed in 5 s, decoding aside), progress ≥4×/s, cancel ≤100 ms, no turn over 8 ms. Missing a target changes the lane before step 4, not after.

## Limits (declared)
Transport 512 MiB (= guest linear memory maximum, `F/⏱️trace/🧮️memory`). Target: 100 MB source for 2D and 3D. Each decoder declares peak memory per source byte and refuses up front, typed, when it cannot fit.

## Patch order, files, owner lane
| # | owner | change |
|---|---|---|
|1|framework|`F/📦️content`: schema, tree, Rust+TS; shared fixture; BLAKE3 checked against a third-party library|
|2|framework + hub|`F/📡️replication` reference line (`🎮️mutation`, `🔗️causal`), both blob-transfers, hub blob admission: content trees|
|3|framework shell|`F/🎠️kernel` `RequestFileOpen`, TS and native ingest; `blob-load` working on every host|
|4a|framework|binary lane, `writeContent`/`readContent`/`releaseContent`, throughput measurement|
|4|flow-core|`Widget::InputContent` (`O/🌊️flow/🗿️artifacts/🌊️flow`), `references()`, feed loop, release on replace/delete/cancel/close, pending state, decoder version in the key|
|5|2D: draw extension, generation2d, drawing importers|replaces 17’s split notes and `draw.io.scene` text with a reference; self-contained scene chunks via `readContent`; resumable SVG/DXF/DWG/PDF|
|6|3D: generation3d, brep and mesh importers, `🧩️extensions/📐️brep`|reference inputs replace text args; resumable STEP/STL/OBJ over 181’s stages; reference outputs|

Each step needs a language-agnostic fixture test: round trip, random offset, resume, cancel, release, damaged leaf, missing leaf, undo.

## Open
1. `F/📦️content` was written 22–23 Dec (probe last): who owns it? Changing its chunk size and reference needs their agreement.
2. The turn grant a 1 MiB answer needs, and several calls in flight per extension instance: unverified.
3. `blob-load` on native: one wasmtime state answers with a fault, another routes `BlobLoad`, wgpu uses `guest_read`. Which run in shipping hosts needs a test.
4. The hub has no blob deletion seen; undone or replaced imports count against the 4 GiB space quota. Collection must respect retained history.
5. DWG encode/decode (third-party, no cursor) and the STEP entity parse are whole-buffer today (181); until replaced they need a lower declared limit.
6. Move `InputImage.src` and draw raster blobs to this reference too? Recommended, after 1–4.
