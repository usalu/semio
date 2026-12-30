# Large PDFs in the browser editor

Method: static reading. Nothing was built or launched.

## Byte path before

Open: picker (`Blob`) -> head sniff -> `readBlobBytesBoundedV1` (copy 1, whole file) -> `withOpenSecretV1` (copy 2) -> `importAppMedia` -> `AppCommand::MediaIn` encode (further whole copies) -> 4 KiB command pages -> guest assembles one command -> PDF decoder -> snapshot -> `keepProgramDocument` (document archive) -> publish.

Save: natural export -> segmented download (4 KiB chunks, paged, progress and cancel) or `exportAppMedia` (one buffer).

## Caps

| Cap | Bytes | Where |
| --- | --- | --- |
| Assembled command (`COMMAND_MAXIMUM_BYTES` = host answer ceiling) | 8 MiB | command ingress: the old Open limit |
| PDF paged natural source | 16 MiB | `PDF_PAGED_NATURAL_SOURCE_MAXIMUM_BYTES`, law `natural-source-limits.json` |
| Natural decode retained output and Pack | 32 MiB | `NATURAL_SOURCE_TOOL_CONTRACT` |
| Document archive (Open keeps the document) | 16 MiB | `DOCUMENT_ARCHIVE_MAXIMUM_BYTES` |
| Segmented download (Save) | 32 MiB | `SEGMENTED_DOWNLOAD_CONTRACT` |
| Original custody | 128 MiB, 16 entries | PDF import |
| Natural source transport | 512 MiB | `NATURAL_SOURCE_TRANSPORT_MAXIMUM_BYTES` |
| Guest linear memory | 512 MiB | `GUEST_LINEAR_MEMORY_MAXIMUM_BYTES` |

## Existing paged mechanism

The guest already implements a paged natural source (instance-open purpose `natural-source`, prepare/begin/page/complete/cancel, one 4 KiB page per exchange, exact receipts). Only the native wgpu host drove it. The browser host had no driver and the component bridge dropped `naturalSourceAck`.

## Design

- Files that fit one command keep the proven `MediaIn` route.
- Larger PDFs use the paged route: the browser opens a fresh instance with the `natural-source` purpose and streams `Blob` slices (1 MiB read window, 4096-byte pages, at most one page in flight). The secret envelope is prefixed as a `Blob` part, so the file is never read whole on the main thread.
- Every exchange is a worker round trip. Progress is acknowledged bytes; the last step stays open until the guest publishes. Cancel sends the `cancel` control and retires the instance.
- Above 16 MiB the file is refused before any read, naming the limit (English and German).
- The per-answer ceiling is unchanged.

## Budget and why not 100 MB

The guest is 32-bit with a 512 MiB ceiling and holds the source pages, the retained original, the typed pages plus object graph, and the Pack at once, each at least in the order of the source size. 100 MB therefore does not fit (estimate, not measured), and the 16 MiB archive and 32 MiB decode and download caps refuse it earlier. 4096 pages cross for 16 MiB; 100 MB would need about 24400.

Reaching 100 MB needs, in this order: lazy lift with the original kept outside guest memory (host-backed paged reads), a paged document archive, then raising the 32 MiB decode and download contracts. Raising constants alone would trade a clear refusal for an out-of-memory trap.

## Passwords, store refusal, throughput (second round)

- The paged route now holds one typed-operation call across the whole transfer, so the decoder's fault page reaches the Open flow and `natural-file.secret-rejected` asks and re-asks in the same dialog as small files.
- A document-store refusal is reported as `file-open-archive-too-large` with the 16 MiB limit. There is no honest smaller up-front number: the archive is `1 + parent Pack + parent SPR + varints`, and the Pack (deflate, over the typed snapshot plus the object graph) depends on the file's content, not on its length. It can only be measured by running the guest.
- Turns: two per page, 8196 for 16 MiB. The real host stack over a fake shard spent 516 ms in total (0.063 ms per turn, longest gap 1.6 ms). Worker round trips, structured clone and guest time are not included.
- No batching: `reactor.wit` states "exactly one staged page per `poll`", the bridge stages one, and the guest holds one pending page and refuses a second. The page is 4096 bytes by `COMMAND_PAGE_MAXIMUM_BYTES` (`FixedCommandPage`) and `ACTOR_BYTE_PAGE_BYTES`. Turns are asynchronous worker round trips and yield through `MessageChannel`, so several fit in one frame without blocking.

## Open points

- A PDF near 16 MiB can still exceed the 16 MiB document archive when kept; it is now named, not prevented.
- The paged route has never run in a browser; it needs rebuilt plugin bundles (bridge change) and a live pass.
- Save is unchanged: the existing 4 KiB segmented download (32 MiB) already pages with progress and cancel.
- The guest does not report decode progress: the bar stays one step short of complete until publication.

## Stage 2 plan: 100 MB (not implemented)

### Copies of the source on Open, counted in code

| # | Copy | Code | Lifetime |
| --- | --- | --- | --- |
| H1 | 1 MiB read window from the `Blob` | `natural-source-exchange.ts` | window |
| H2 | 4 KiB page slice | same | page |
| H3 | the page again as a `BigInt` word tree | `createActorBytePage` | page |
| H4 | structured clone of H2 and H3 to the shard worker | shard transport | page |
| H5 | `list<u8>` lowered into guest memory as `Vec<u8>` | `stage_command_page` | turn |
| G1 | `FixedCommandPage` box | `wit_command_page_to_kernel` | page |
| G2 | append into the retained paged source | `📥️natural-source.rs` `poll_page` | whole decode |
| G3 | original custody for byte-exact Save | PDF `original_custody::retain` | document |
| G4 | stream bodies in the object graph | `🔗️xref/📥️retained-graph` | document |
| G5 | typed lift (pages, fonts, images) beside the graph | `PdfSnapshot` | document; size not determined |
| G6 | genesis Pack (shared through `Arc`, not copied again) | `AdmittedArtifactGenesis` | document |
| G7 | `files.pack.clone()` on each archive read | `document_load_archive` | request |
| H6 | one exactly sized archive buffer, then stored and read back | `encodeDocumentArchiveBytes` | keep |

Resident sizes were not measured. Counting only G2, G3, G4, G6 and one G7 at about one source length each, 100 MB needs about 500 MB before G5, against `GUEST_LINEAR_MEMORY_MAXIMUM_BYTES` = 512 MiB. Raising limits alone cannot work.

### Target memory budget (design goal, not a measurement)

Guest holds at any time: a bounded source page cache (8 MiB), the xref index, the lifted objects of the visible pages, and edit operations. The original stays in the host blob store and is never copied into linear memory as a whole.

### Order

1. **Measure first.** A native Rust test recording peak allocation and Pack length for 1, 4 and 16 MiB fixtures (incompressible images, compressible text). Crates: `semio-s-artifact-stdio-pdf`, `semio-framework-trace`.
2. **Host-backed original.** A content-addressed blob the guest reads by range (extends `📥️original-media`), replacing G2 and G3. Crates: `semio-plugin-decl-media`, `semio-plugin-reactor-core`, `semio-plugin-reactor-wit-bridge`; files `📜️reactor.wit`, the component bridge, `natural-source-exchange.ts` (hand the `Blob` to the host store instead of paging it through turns; removes H1-H5 and G1).
3. **Lazy lift.** Decode xref and page tree only; streams stay ranges into the blob (G4, G5). Crate: `semio-s-artifact-stdio-pdf` (`🔗️xref`, `🚪️io/📥️import`, snapshot schema: stream body becomes `blob range | inline bytes`).
4. **Paged document archive.** The Pack references the original blob instead of embedding stream bodies, and members cross in chunks (G6, G7, H6). Crates: `semio-os-channel-archive`, `semio-plugin-document-media`, `semio-framework-replication-codec`; files `📦️archive/🧬️schema`, `🧭️reopen-route`, `🪢️wire-contracts`, `🗄️document-archive-load` (`📥️paged-parent.rs` `PackLimits`), store worker folder write.
5. **Incremental Save.** Original blob ranges plus appended update, streamed through a paged download; raise `SEGMENTED_DOWNLOAD_CONTRACT` total from 32 MiB. File `📤️segmented-download`.
6. **Raise admissions last**, each from step 1's numbers: `PDF_PAGED_NATURAL_SOURCE_MAXIMUM_BYTES`, `natural-source-limits.json`, `NATURAL_SOURCE_TOOL_CONTRACT` (`semio-plugin-decl-registry`), `PAGED_FORMATS`, custody 128 MiB.
7. **Throughput**, only if step 2 is not taken: 100 MB is 25600 pages and 51200 turns. A multi-page poll needs `reactor.wit`, `semio-framework-replication-command-ingress`, the guest's single pending slot and the bridge.

### Recompile

Every framework crate above plus all their dependents. `reactor.wit` and `semio-framework-replication-codec` changes rebuild every plugin component and the native hosts; do steps 2 and 4 each as one batch.
