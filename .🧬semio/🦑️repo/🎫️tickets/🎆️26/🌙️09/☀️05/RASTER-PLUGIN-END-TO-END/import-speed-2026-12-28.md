# ⏱️ Import and reload times, module ef60d624 (packed site poc-lxcAvn)

Measured 2026-12-28, 00:55–01:05, headless Chrome on this Mac from the messages between page and workers.
The machine was **not idle** (load average 11–18, Rust builds running), so absolute times are upper bounds.
Scripts: `🗑️generated/timing/` (`time.ts`, `time2.ts`, `time3.ts`, `prof.ts`).

## Import (seconds after the file is chosen)

| Phase | 1600×1200 | 2000×2000 | 4000×3000 |
|---|---|---|---|
| Read file + base64 on the page | 0.07 | 0.14 | 0.32 |
| Transfer to the program (one 4 KiB page per turn) | 1.7 (597 turns) | 3.3–3.9 (1236–1574 turns) | 9.4–10.8 (3751–4694 turns) |
| Program work: decode, resample, publication | 5.0 (54 turns) | 8.7–11.0 (94 turns) | 22.6–24.9 (258 turns) |
| — of which idle between turns | 0.33 | 0.63 | 0.64 |
| **Layer listed** | **6.8** | **12.0–15.0** | **31.1–36.0** |
| Picture finished rendering | 8.2 | 18.2–19.1 | 37.0–43.0 |

4000×3000 sends the full original (13.9 MB of base64) and lets the program decode 12 MP and resample it.
2000×2000 sends 4.6 MB. That is the difference between them. With the single 4 MP limit (relink 5 plus a refreshed
descriptor) the page resamples first, so 4000×3000 then sends about what a 4 MP picture sends.

## Reload, one 2000×2000 photo (seconds after navigation)

| Phase | Time |
|---|---|
| Shell ready | 1.0 |
| Load command, 15.3 MB in 3907 pages | 2.3 → 3.4 |
| Program work after transfer | 18.4 (267 turns) |
| **Layers listed** | **22.5** (4000×3000: 23.2) |
| Picture finished | 24.3 (4000×3000: 26.6) |

Undo of the imported layer: 1.3–1.5 s (2000×2000), 2.1 s (4000×3000).

## Why an earlier probe said 83 s

That run had guest diagnostics switched on and a tap that serialised every worker message, at load ≈ 18.
Without them the same import takes 31–36 s, in line with a550e0532's 31 s.

## What the numbers rule out, and what is not measured

- Waiting between turns is **not** the cost: 0.3–0.6 s of 5–25 s. "One small grant per frame" is disproven for the work phase.
- The cost is program CPU (≈ 6 s per 4 MP import, 18 s per 4 MP reload) and the 4 KiB-page transfer (≈ 2–3 ms per page).
- Decode, resample, composition, hashing and save inside the program are **not split**: the release module has no
  function names (no `name` section), so the CPU profile shows only `wasm-function[n]`, and no single one dominates
  (top 1.0 s of 11 s).
- Page: long tasks total 0.8–1.6 s, longest 0.17–0.33 s; after the layer appears the whole 8–17 MB asset crosses
  between page and the backbone worker five times.

## Targets (import < 3 s, reload < 3 s, undo < 0.3 s)

Not reachable from the page. Next steps, in this order:

1. A build with function names (`strip` off) to attribute the program's 6 s and 18 s.
2. Candidate, unproven: the release profile is `opt-level = "s"` with `opt-level = 3` only for value and job crates;
   pixel, deflate, base64, hash, JSON, store and archive crates are built for size.
3. Larger command pages or bytes instead of base64 (guest contract, Rust).
4. Page side: show the picked picture at once as a placeholder while the program works.

## Build experiment (approved)

A build with function names (`strip` off) and `opt-level = 3` for these crates; the lean profile builds them at `s`
(`semio-framework-value*`, job and retained-command crates are already at 3, pack and replication-codec at 2):

```
semio-framework-deflate semio-framework-hash semio-framework-io-base64 semio-framework-io-binary-source semio-framework-pack semio-framework-pack-format semio-framework-pack-format-retained semio-framework-pack-intrinsic semio-framework-pack-io semio-framework-pack-json semio-framework-pack-json-canonical semio-framework-pack-json-core semio-framework-pack-json-native-input semio-framework-pack-json-output-receiving semio-framework-pack-json-source semio-framework-pack-json-source-sink semio-framework-pack-record semio-framework-pack-record-encode semio-framework-pack-record-encode-cursor semio-framework-pack-record-preflight semio-framework-pack-record-retained semio-framework-pack-source semio-framework-pixels semio-framework-pixels-bmp semio-framework-pixels-codecs semio-framework-pixels-colour semio-framework-pixels-decode-turn semio-framework-pixels-gif semio-framework-pixels-image semio-framework-pixels-jpeg semio-framework-pixels-png semio-framework-pixels-raster semio-framework-pixels-resample semio-framework-pixels-tiff semio-framework-pixels-tiles semio-framework-pixels-webp semio-framework-replication-codec semio-os-channel semio-os-channel-archive semio-os-channel-archive-ingress semio-os-history-codec semio-os-host-media-raster semio-os-pack semio-os-spr semio-os-store-codec-registry semio-os-store-engine semio-os-store-engine-bundle semio-os-store-engine-close semio-os-store-engine-command semio-os-store-engine-core semio-os-store-engine-derived semio-os-store-engine-live semio-os-store-engine-member-group semio-os-store-engine-owners semio-os-store-engine-replay semio-os-store-engine-stage semio-os-store-snapshot-clone semio-os-store-text-io semio-os-vcs semio-s-artifact-raster-raster semio-s-artifact-raster-raster-content semio-s-artifact-raster-raster-diff semio-s-artifact-raster-raster-editor-content-work semio-s-artifact-raster-raster-editor-store-preparation semio-s-artifact-raster-raster-host-pixel-pipeline semio-s-artifact-raster-raster-import-ingress semio-s-artifact-raster-raster-io semio-s-artifact-raster-raster-io-formats semio-s-artifact-raster-raster-io-media-bridge semio-s-artifact-raster-raster-model semio-s-artifact-raster-raster-mutations semio-s-artifact-raster-raster-mutations-layers semio-s-artifact-raster-raster-mutations-pixels semio-s-artifact-raster-raster-owned-map semio-s-artifact-stdio-binary-snapshot semio-s-artifact-stdio-deflate semio-s-artifact-stdio-deflate-snapshot semio-s-artifact-stdio-deflate-zlib semio-s-artifact-stdio-png semio-s-artifact-stdio-png-schema semio-s-artifact-stdio-png-snapshot semio-s-artifact-stdio-semio-image semio-s-artifact-stdio-semio-image-import semio-s-artifact-stdio-semio-image-snapshot 
```

The size of the optimised core must be reported with it (today 124 MB; limit about 1 million functions, today 529 683
linked).

## WebAssembly SIMD (later, separate step)

`+simd128` also needs the component transpiler and the optimiser to accept SIMD, and it drops browsers without it.
Fixed-width SIMD is available from Chrome and Edge 91, Firefox 89 and Safari 16.4 (iOS and iPadOS 16.4).
A fallback build would be needed only for Safari and iOS older than 16.4 and for Chromium older than 91; a page detects
support with `WebAssembly.validate` on a minimal SIMD module. These version numbers are from memory and are to be
confirmed against a compatibility table before the step is taken.

## Passes over one 4 MP photo (2000×2000: file 4.6 MB PNG, decoded 16 MB)

By reading `~/.l/raster/second` (no hit counts from a running program); times only where stated. `IO` =
`✳️any/🚪️io`, `ED` = `✳️any/✏️editor`.

### Import

| Pass | Place | Bytes | Needed? |
|---|---|---|---|
| Read the file | `ShellHelpers/📷️picture-import` `picturePreviewV1` | 4.6 MB | needed |
| Browser decode; alpha scan of a non-JPEG | same, `browserPictureCodec` | 16 MB, 16 MB walked | decode once; the scan only picks the preview format |
| Keep the original (hashed by the keeper) | `ports.keeper.keep` | 4.6 MB | needed |
| Base64 on the page (a small file is its own preview) | `dataUrl` | 4.6 → 6.1 MB | only because the wire is text |
| Cut into command pages, one page per turn | `createShardCommandIngressPages`, `🚚️handle-turn-drive` | 1236–1574 pages, 3.3–3.9 s | **avoidable**: the guest takes one 4 KiB page per turn |
| Assemble, base64 back | `ED/🎞️reserved-import/🪜️base64` `Base64Ingress` | 6.1 → 4.6 MB | only because the wire is text |
| Inflate and unfilter | `PngIngress` | 4.6 → 16 MB | needed |
| Content hash of the pixels at publication | `🏠️host/🧰️owned/🖼️asset-publication` (32 KiB steps) | 16 MB SHA-256 | needed once |
| Clone and hash again when a diff is applied | `🧬️schema/🔺️diff/🌲️layer-tree-apply` → `mint_raster_image_child` | 16 MB copy + 16 MB SHA-256 per apply | **avoidable** (the diff should share the image; `RasterAssetsDelta` owns it) |
| Inverse of an asset change | `🔺️diff/🧮️inverse-and-absorb` `raster_image` | 16 MB copy | **avoidable** |
| History record | `IO/💾️binary/🧬️mutations` `encode_op` | 16 MB, two buffers | once; the borrowed `projected_source` needs no buffer |
| Picture for the view: PNG encode | `IO/🎞️scene-projection` `encoded_image` → `encode_png_rgba8` | 16 → ≈9.4 MB; **5.5 s native** (`opt-level=s`), 5.0 s at 3 | needed, but not this slowly |
| Base64, quoting copy, content hash of that text | same, `SceneContent::insert` | 9.4 → 12.6 MB, three passes | the quoting copy is avoidable |
| The asset between page and backbone worker | page | the whole 8–17 MB asset five times (measured) | **avoidable** |
| Browser decode for display | page | 16 MB | needed |

### Reload

| Pass | Place | Bytes | Needed? |
|---|---|---|---|
| Load command: the archive with the pixels uncompressed | shell → program | 15.3 MB, 3907 pages, 1.1 s | compressed pixels would be ≈ 9 MB |
| Decode the archive and replay the history | program | ≥ 16 MB decoded, hashed per apply, cloned as above | not split |
| PNG encode, base64, hash for the view | as above | 16 MB; the same 5.5 s native | needed, but not this slowly |

SHA-256 and base64 are not byte-by-byte hot spots of this size (three 16 MB hashes are a few tenths of a second).
The deflate search is: up to 128 chain steps at every byte of a photograph.

## The three changes with the largest gain

1. **A fast PNG for the view** (in `check` and `second`, not compiled): match chain 8 instead of 128 (table below;
   about 5 s native off every import and every reload of such a photo). Exports keep the full search. Code:
   `🔲️pixels/🗜️deflate` (`zlib_compress_quick`), `📤️png-encoding-core` (`encode_png_rgba8_quick`),
   `IO/🌉️semio-bridge` (`raster_view_asset`), `IO/🎞️scene-projection`. Law:
   `a_quick_picture_decodes_to_the_same_pixels_and_stays_near_the_size`.
2. **More than one command page per turn, or larger pages** (3–10 s of each import). A guest contract change
   (`COMMAND_PAGE_MAXIMUM_BYTES`, one `commandPage` per turn); needs a compiler and both sides at once. Not written.
3. **Stop moving the decoded image around**: share it in `RasterAssetsDelta` (no clone, one hash per image), and have
   the page hold one copy of an asset instead of sending it five times. A schema type change plus page work; not written.

`opt-level = 3` alone should not be expected to fix the encode: 5.46 s → 4.97 s for the full search.

## Why the view picture is compressed at all (2000×2000 photo)

The picture travels to the page as base64 text in 128 KiB resource pages, about **5.4 MB of text per second**
(measured: 14 messages of 266 KB in 0.6–0.8 s). Encode times native at `opt-level=s` on a synthetic photo (a module in
WebAssembly is slower, factor not measured); page decode measured in the built-in browser.

| Way | Encode | Text sent | Transfer | Page base64 + decode | Total |
|---|---|---|---|---|---|
| Full search (chain 128, today) | 5.46 s | 12.6 MB | 2.3 s | 0.2 s | 8.0 s |
| Chain 32 | 1.33 s | 13.0 MB | 2.4 s | 0.25 s | 4.0 s |
| **Chain 8 (chosen)** | 0.54 s | 13.7 MB | 2.5 s | 0.25 s | **3.3 s** |
| Stored, no filter | 0.08 s | 21.3 MB | 4.0 s | 0.5 s | 4.6 s |
| Raw pixels | 0.03 s | 21.3 MB | 4.0 s | 0.5 s | 4.5 s |

Stored and raw lose because the transfer is the slow part, and they hold 1.6 times the text in the program's memory
for every image shown. Stored passes chain 8 only once the transfer exceeds about 36 MB/s (0.21 s less encode and decode against 7.6 MB more text); an earlier version of this line said 10 MB/s, which was wrong. Chain 4 is no faster than
chain 8 by a margin (0.48 s) and larger.

An edit of a layer gives its image a new content key, so **the whole image is encoded and sent again**
(`IO/🎞️scene-projection` `encoded_image` is keyed by `child_id`).

## Changes 2 and 3, written into `second` (not compiled)

**Several command pages per turn.** The wire already carried `following` pages (natural files); generic commands now use it.
The host offers more pages while turns stay short (`nextCommandPageBatchV1`, target 16 ms per turn, at most 64 pages =
256 KiB), the program admits them in order while its time slice lasts and names the last one it took; the rest is offered
again. Cancel is heard between turns. Vectors: `📮️shard-client/🧪️tests/📥️command-ingress-pages/📚️batch.json` (9 rows pass
against the TypeScript), `⌨️command-ingress-turn/🧪️tests/⛓️following`. Native hosts still send one page, which stays valid.

**No copy of the decoded image when a change is applied.** `RasterAssetsDelta` entries are `SharedRasterImage` (an `Arc`,
same wire form); `add-layer-asset` and its inverse alias the pixels; the applied child holds them and their content identity
is computed once for as long as anything holds the allocation (`mint_shared_raster_image_child`). Law:
`shared_pixels_are_not_copied_and_keep_their_content_identity`. Still copied: `encode_op` (two buffers) and the painters'
source clone.

**Not done:** the moves of the asset in the page (five crossings of the whole image between page and backbone worker).
They need a trace of which shell code sends each message.

## Can the page fetch faster on the existing path? No change made

- **The page already asks for more.** `SceneContentStore.batch` asks up to 786 432 bytes and 96 resources, and
  `setFormPage` refreshes on a microtask (no debounce for resource requests).
- **The program answers about 262 KB (two 128 KiB pages) per render** in the recorded run. `content_carrier` sizes the
  answer by what the UI document's node, item and byte credits leave (`room.leaves(leaf)`, `TREE_WINDOW_BODY_NODE_BUDGET`,
  capped by `WINDOW_RESOURCE_CONTENT_BATCH_BYTES` = 768 KiB). The 768 KiB constant is therefore not what binds. Which
  credit binds is not proven: it needs a native run that prints `leaves` and `free` for this scene.
- **The fetch is tied to the render turn by contract**: a request is part of the window's view state and its answer is a
  carrier node in the UI patch. One refresh per body is in flight at a time. A turn of its own, or more than the UI
  document's credits, is a change between page and program. So the compression table above stands (chain 8).

## The 16 MB moves after an import (from the recorded messages and the code)

For one 2000×2000 import, between the file read and the listed layer (sizes are the raw pixels plus a small header):

| Order | Move | Size |
|---|---|---|
| 1 | program worker → page, turn result with one effect | 16.0 MB |
| 2 | page → store worker, `wire` | 16.0 MB |
| 3, 4 | program worker → page, two `command-complete` turn results, 0.4 s apart | 16.0 MB each |
| 5 | page → store worker, `wire` | 16.0 MB |
| 6 | store worker → page, `wire` | 16.0 MB |

The `wire` messages match `createBackboneWorkerTransport` (`🔌️plugin/⚡️effect-backbone`): the program's backbone
`send-message` effect is posted to the store worker as `publishPreview` carrying the whole operation, which holds the
image, and the store's `preview` event comes back and is fanned out to subscribers. That function also copies the payload
into a JavaScript number array (`[...payload]`) before encoding it, a very large allocation for 16 million bytes, and
posts without a transfer list. **Inferred, not proven:** the recording has sizes and directions but no effect names, and
why the program answers twice (moves 3 and 4) is not known. The proof is one run with the tap also noting effect tags.

What would remove them: the operation should name the image by its content address (the store already has the bytes from
the save), and a preview should not be published when nobody else has the document open. Both change what an operation or
the store expects, so neither is written.

## Correction: no operation preview is sent (2026-12-28)

The section above tied the `wire` messages to `createBackboneWorkerTransport` and `publishPreview`. **That is wrong:**
that function has no production caller (only tests). The page posts the program's `documentBackbone` message
(`🔒️identity-document-ports/📎️hub-port-and-document-backbone`), which is **the save of the operation itself** and has to
stay. What the store sends back (`wire`, 16 MB) is not identified; a run with message names will say.

With no other tab open the store worker still posts local operations on its `BroadcastChannel`
(`♻️artifact-lifecycle`), which copies them with nobody listening; the recording cannot see that channel. Skipping it
needs the worker to know the other tabs, which it does not today.

**Posted by transfer now (`second`):** `postBackboneWorkerRequest` in `🛰️backbone/🧱️worker-wire`, used for that save, so
the encoded operation moves instead of being copied. Test `🧱️worker-wire/🧪️tests/📮️post`.

**Plain number arrays for bytes that can be large** (not changed; each is a type shared with the program or the space):
`🌉️wire-bridge` `encodePackPayload` (`Array.from` of an operation payload, on the shared-space path),
`🚀️artifact-bootstrap` line 450 (`inline: {pack, spr}` of a whole document), and `[...payload]` in the unused transport.
The local save path uses typed arrays.
