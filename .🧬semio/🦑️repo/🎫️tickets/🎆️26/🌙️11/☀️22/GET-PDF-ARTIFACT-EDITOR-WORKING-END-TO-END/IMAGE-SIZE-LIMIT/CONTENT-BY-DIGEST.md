# 🗃️ Image content named by digest (design, 2026-12-23)

No host code. Schema, fixtures and their check: `CONTENT-BY-DIGEST/` (`bun test content.test.ts`: 6 pass). Everything about today's code is from reading.

The host holds the bytes. History and sync carry `{digest, length, mediaType}` and, on the image, `width`, `height`, `components`, `bits`, `predictor`, `softMask`.

## Prerequisite, independent of this design

A picked image on a hub document is refused today at any size (`README.md`, "Sync"): its rows carry the tool `…#original-media`, the guest never builds the atomic carrier such rows require, and the hub has `ATOMIC_SOCKET_PERSISTENCE_ENABLED = false`. With content by digest the edit is under 1 KiB per image, so it needs no atomic carrier: **mint an ordinary transaction for it**. Until then either that or the hub's atomic admission is needed for any shared image.

## Contract

- **Digest** `blake3:<hex>`, the address the hub's blob routes and `DocumentOriginalImageSelector` already use.
- **Content** is exactly the PDF stream body: the JPEG file (`image/jpeg`, `DCTDecode`), or a Flate stream (`application/vnd.semio.pdf-flate`), for PNG the concatenated `IDAT` with predictor 15, or a re-encoded plane.
- **Envelope content list.** A host cannot read a plugin's operation, so each envelope lists the references it introduces or restores (forward and inverse). The store, hub and collector read only this list. It is a field of the causal wire format.
- **Ordinary edit.** `SetImage` plus paint; undo and redo are unchanged and move no bytes.

## Storage

| Replica | Local store | Shared |
| --- | --- | --- |
| React, wgpu in a browser | origin storage keyed by digest, the existing blob cache (512 MiB budget) with entries named by any open history pinned, not evictable | hub |
| Folder document | `content/<hex>` beside the archive, written before the archive that names it | the folder |
| wgpu native | content directory in the document's local store | hub or folder |
| Hub | the existing payload store, `PUT`/`GET`/`HEAD /spaces/{space}/blobs/{hash}` and the socket-bound paged original upload | — |

Local-only and shared documents use the same references. Ephemeral lanes never name content.

## Writing and order

1. Pick, drop or paste: the host reads the file once, in pages, into its store, computing the digest; progress per page; cancel discards the partial entry. The guest gets the receipt and the header bytes, never the whole file.
2. Admission before storing (fixtures `admissions`, and the pixel check from the header).
3. The guest makes the edit. It commits locally at once.
4. **Content before edit.** The outbox holds an edit until the hub answers it has every digest (`HEAD`, else paged upload, resumable by offset). Fixtures `deliveries`.
5. The hub refuses an edit that names content it lacks with a transient refusal (the existing resend path), so a lost upload heals.

PNG with alpha, palette or interlace is re-encoded between 1 and 3: two scanlines and a deflate window in the guest, output pages to the host store.

## Sync, late joiners, offline

- Peers receive the small edit at once and fetch content when they first draw or save it, in pages, verifying the digest. Until then the image is a placeholder with progress; a failed fetch names the image and offers a retry. Never an empty success.
- Tabs of one origin share the store; across `BroadcastChannel` alone (no hub, no folder) content is already there.
- A late joiner replays history or a checkpoint as today and fetches only what it shows. A checkpoint carries the content list of everything it can restore.
- Short gaps: content and edit are both persisted locally before anything is sent; upload resumes; the sync label stays "behind" until the edit is acknowledged. A full local store refuses the insert before any edit exists. Long offline periods are not a goal (CLAUDE.md).

## Lifetime (fixtures `collections`)

Kept while any history the document can still restore names it: applied, undone, other alternatives, checkpoints, inverses. Undo never deletes. Released only when history compaction removes the last mention. Local stores sweep on close; the hub marks from its log and checkpoints per space and sweeps after a grace period longer than the maximum upload-to-commit gap, so an upload whose edit is still queued survives. Deleting a document releases its mentions; another document in the space may still hold the digest.

Copying an image into another document copies the reference; into another space, the content too.

## Export and save

The guest reads content by range (16 KiB pages, the existing document-original receipts) and writes the stream in turns with progress and cancel; no second copy in linear memory, predictor and Flate streams are written as stored. Save refuses, naming the image, while content is missing. Previews decode from the store in the host; the guest sends digest and placement, not pixels.

## Hosts

| Host | Needs |
| --- | --- |
| React worker | paged file to store, outbox gate, lazy fetch, placeholder |
| wgpu native | the same in Rust actors: filesystem store, hub HTTP, native picker streams from the file |
| wgpu browser | the page's store through the existing page door |
| MCP gateway | no picker; `export` fetches through its hub session; artifact reads expose digest, length, type, never bytes; inserting by an agent, if wanted, is an upload tool with the same admission |

## Trust

Every receiver verifies the digest. Read and write are authorized per space by the existing blob routes; knowing a digest from another space grants nothing. A reference is untrusted input: length and type are checked against the received bytes, and pixels against the header.

## Limits

| Limit | Value | Basis |
| --- | --- | --- |
| Per content | 33,554,432 B | the target; 8,192 transfer pages of 4 KiB |
| Per document | 536,870,912 B | the local blob cache budget; a proposal |
| JPEG pixels | 67,108,864 | already declared |
| PNG pixels | set from a measurement of the streaming path | 50 MP is the target |
| Envelope | 262,144 B (unchanged) | references are far below it |

To confirm: the hub upload path's own size bound (not found by search) and the space quota. The 8 MiB picker-loan cap (`RAW_MEDIA_BYTES`) must not apply to stored content.

## Interface batch

One step: (1) loan to stored content, with receipt; (2) ranged content read for the guest (`blob-custody.wit` has the shapes; its browser host use was not found); (3) the envelope content list (causal wire, hub, log, checkpoints); (4) the largest content length in the file request and media intake. Migration: none. `PngGraphWriter`, the hex graph parts and inline picked-image bodies are removed with it.
