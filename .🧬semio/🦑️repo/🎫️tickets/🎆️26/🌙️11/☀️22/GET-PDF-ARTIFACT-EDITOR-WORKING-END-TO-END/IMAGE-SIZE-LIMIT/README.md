# 🖼️ Image size limit of PDF insert (2026-12-23)

**Result: the limit is not raised. 524,288 bytes and 262,144 PNG pixels are declared, but by reading less than that commits, and nothing picked reaches another user on a hub document (next section).** 32 MiB and 50 megapixels need image content held by the host and referenced by digest, which needs a new interface version (`../INTERFACE-BATCH.md`, last entry). What is delivered: one declaration of the limits, separate file-size and pixel refusals naming the limit in English and German in both hosts, a pixel check before any allocation (JPEG had none), and removal of a declared 4 MiB JPEG limit that nothing enforced.

Nothing Rust was compiled, formatted (`rustfmt` is not installed for the repo toolchain) or run. TypeScript was run with bun on copies, not typechecked. Nothing was seen in a running app.

## Sync: the finding, followed through (supersedes what the first trace said)

The question was whether a JPEG of about 190 to 512 KiB reaches another user. **It does not, and neither does a smaller one. Nothing is lost silently.**

| File | Guest (Rust, read) | Worker (TypeScript, run) | Hub (Rust, read) | The first user |
| --- | --- | --- | --- | --- |
| above about 256 KiB (PNG: about 128 KiB, its parts are hex) | the whole edit's causal message must fit 262,144 B and is built **before** commit (`ArtifactOriginalEditWire::admit`, `outbound` is always true for a picked image): refused, also on local documents | the codec refuses 260 and 500 KiB | — | a failed import job; the exact notice is unproven |
| up to about 256 KiB, hub document | commits; rows carry the tool `…#original-media`; no code writes the atomic carrier prefix | sends an **ordinary** `Commands` batch; on refusal drops it, posts the rollback and `commandOutcome` rejected | `CommandBatch::new` refuses such rows ("require authenticated atomic admission"); `ATOMIC_SOCKET_PERSISTENCE_ENABLED = false` closes the socket on atomic parts | the image appears, then is taken back with "change rejected by the hub" |
| up to about 256 KiB, folder or tabs | commits | ordinary message | — | works |

Tests: `SYNC-FINDING/sync-limit.test.ts` (7 pass: real codec at 180, 260, 500 KiB, one row and 32 KiB rows, real refusal mapping) and `SYNC-FINDING/worker.test.ts` (1 pass: the real worker sends the batch, and rolls back on a scripted refusal). Payloads are the file length, a lower bound of the real Pack encoding, since JPEG does not compress. The hub and guest columns were not run: **one Rust run should confirm both** (insert 100 KiB and 300 KiB JPEGs into a hub document).

No patch: the loss is visible by reading, so none was called for. `REMOTE-DELIVERY` (A2) changes delivery from hub to window; it does not touch outbound admission, and the rollback reaches the window through its queue (read, not run together). A fix is a decision for the owners of the media transaction and the hub: enable atomic admission and write the guest's carrier (2 MiB total, rows still 256 KiB), or mint an ordinary transaction for picked images that fit one batch (loses atomicity across batches).

## Trace: every limit from file to page

Values are read from the source after all landing patches. "Above it" is read from code unless marked.

| Stage | Limit | Where | Why it exists | Above it |
| --- | --- | --- | --- | --- |
| Declared media limit | 524,288 B for PNG **and** JPEG (`PNG_GRAPH_MAXIMUM_BYTES`) | `🚪️io/📦️foreign-artifacts`, used by `📂️picker-work.rs` and the media intake | 16 parts of 32 KiB in the PNG graph | host refuses before reading (`import-size-limit`) |
| Declared, not enforced | JPEG 4 MiB, 64 Mi pixels | `🖼️image-route` (`PAGED_DCT_*`), `🧮️baseline-resource.rs` (`MAX_PICKED_JPEG_BYTES`, admission with no production caller found) | planned DCT lane | no effect: the route is consulted for PNG only, so **JPEG had no pixel limit at all** |
| Data URL completion | 24,546 B, 4,096 px; command wire 48 KiB | `🧵️decode.rs`, `📥️admission.rs` | one contiguous command | refused |
| Picker loan | 8,388,608 B (`RAW_MEDIA_BYTES` = `COMMAND_MAXIMUM_BYTES` = host answer ceiling) | `🧾️picker.rs` (`min(N, …)`), wgpu `NativeOriginalMediaRequest::parse`, TS `originalMediaRequest` | assembled command ≤ one host answer | the loan is capped or refused as invalid |
| Transfer pages | 4,096 B per page, 2,048 pages, one in flight, two turns per page | `original-media-sender.ts`, `🌉️fixed-page.rs` | fixed ingress page | progress and cancel work |
| Turn grant | 64 items, copy 1 MiB (cover of 688,784), capacity 16 MiB, release 1 MiB | `🏇️mounted-owner` `INTERACTIVE_COMPONENT` | bounded turn | JPEG path checks `copy = length + rows` and `capacity = 2 × length + 4096 + rows` against it and refuses, so about 1 MiB is its ceiling whatever is declared. The picker job's actual issued grant was not confirmed. |
| Turn fuel | JPEG: one turn copies the whole file (`vec![0; length]`), then hashes and converts it | `📬️format-work.rs`, `place_jpeg` | none | a long turn, no progress inside it, no cancel inside it |
| PNG decoding | 262,144 px, 524,288 B, `bytes / 12` chunks | `PngDecodeLimits` | RGBA held whole (1 MiB at the cap) | decoder refuses; shown as a generic fault before this patch |
| JPEG decoding | none; bytes pass through as DCT | `📸️jpeg.rs` | — | before this patch any 16-bit dimensions were accepted |
| Mutation / event | PNG: one `InsertObject` per 32 KiB part, hex (64 KiB each). JPEG: **one** `InsertObject` holding the whole file | `🧱️graph-writer.rs`, `📸️jpeg.rs` | — | see next two rows |
| Sync to other users | 262,144 B diff plus inverse per envelope; hot message 262,144 B; atomic group 2 MiB | `📡️replication/…/🔗️causal` | wire bounds | see the section above |
| Store one item | 1 MiB retained footprint | `🏪️store/🎮️one-item` | bounded preparation | whether the paged mutation route is measured against it was not established |
| History | canonical edit 16 MiB; member envelope 256 KiB | `🏪️store/🧵️canonical-edit`, `📦️codec` | bounded sealing | edit refused |
| Persistence | document archive 128 MiB; reopen is contiguous above 4 MiB with members | `📡️spr/…/📦️archive` | — | not kept or not reopened |
| Guest memory | 512 MiB linear; 363 MiB decode budget (85 % less 8 MiB stack and 64 MiB) | `⏱️trace/🧮️memory`, `🔁️controlled` | 32-bit guest | trap or refusal |
| Export and save | segmented download 128 MiB; export decodes each PNG plane again (`lower_source_plane`) | `📤️segmented-download`, `📦️foreign-artifacts` | — | save refused |

## Why not higher without the interface step

| Target | Needs | Against |
| --- | --- | --- |
| 32 MiB JPEG as one edit | at least 33,554,432 B in history and on the wire (64 MiB as hex parts) | 8 MiB loan, 16 MiB canonical edit, 256 KiB envelope |
| 32 MiB JPEG in 32 KiB parts | 1,024 parts, 64 MiB hex | 16 MiB canonical edit |
| 50 MP PNG | 200,000,000 B contiguous RGBA | 16 MiB turn capacity |

Arithmetic only; nothing was measured.

**About 7 MiB in 32 KiB parts is not reachable without an interface change** (an earlier version of this file said it was; that was wrong). Confirmed by reading:

| Bound | Value | Applies to a multi-row picked image |
| --- | --- | --- |
| causal message of the whole edit | 262,144 B | **yes, before commit; this decides** |
| atomic carrier | 2 MiB, 256 KiB per row | no producer, hub admission off; would give about 1 MiB of JPEG as hex parts |
| canonical edit | 16 MiB | yes, not reached |
| gesture rows | 65,536 | yes, not reached |
| one-item retained bytes | 1 MiB per mutation (the gesture takes the maximum, not the sum) | yes, not reached by 32 KiB parts |
| document archive | 128 MiB | yes, not reached |

So no patch for it.

## Design for the full target (after the interface step)

The full design is `CONTENT-BY-DIGEST.md`; the outline:

1. Pick: hosts stream 4 KiB pages (as today) into host content storage; the guest sees header bytes and a digest only. No guest copy of a JPEG.
2. Check: file size from the loan; pixels from the header (this patch), before anything is stored.
3. JPEG: the edit is `SetImage` + paint with `{digest, length, width, height, orientation}`. Under 1 KiB.
4. PNG, 8-bit gray or RGB, not interlaced: concatenate the `IDAT` chunks into one stored stream, written as `FlateDecode` with `/Predictor 15`. No decoding.
5. PNG with alpha, palette or interlace: inflate, unfilter and deflate row by row in bounded turns into two stored planes. Holds two scanlines and the deflate window, not the image. Needs a streaming encoder in `semio-framework-pixels` (not checked).
6. Progress in bytes through the existing transfer row; cancel releases the stored content.
7. Sync: content first, by digest, once; then the small edit. Save reads ranges.

Declared limits then: 33,554,432 B (needs the 8 MiB loan cap lifted for stored content), JPEG 67,108,864 px, PNG to be set from step 5's measurement.

## What the patches change

`image-limits-guest.patch` (11 files)

- `🖼️image-route`: the one declaration `IMAGE_MAXIMUM_BYTES`, `PNG_MAXIMUM_PIXELS`, `JPEG_MAXIMUM_PIXELS` (64 Mi, the value the route already declared); header-only `declared_pixels`, `exceeded_pixels`; `PAGED_DCT_*` removed.
- `🚫️refusal.rs`: pixel refusal after the cut-off check, before decoder admission and before the JPEG copy. New fault `stdio.pdf.image-too-many-pixels`; `image-too-large` now names the limit in KiB. English and German.
- `📂️picker-work`, `📬️format-work`, `📥️admission`: read the one declaration. `🧵️decode` and the module take the inline limits from the route.
- Fixtures: new `🧫️fixtures/🖼️image-limits` (13 cases, both sides of each limit, 12 MP JPEG, screenshot PNG, two bombs) with a libvips test; the route fixture's 2.1 MB JPEG is now `refused`.
- `🧮️baseline-resource.rs` still says 4 MiB (no production caller found; left).

`image-limits-hosts.patch` (15 files)

- React: `import-size-limit` reads "… is larger than the {limit} MiB this import accepts." (German alike), with the limit from the request.
- wgpu: `import_size_notice`; `FileOpenRefusal.maximum_bytes`; native image picker shows it instead of the raw text `original-media.extent`.
- Fixture `original-media-limit-notice-cases.json`, run by both hosts.

Both hosts take the number from the guest (`maxFileBytes`, `originalMedia.maximumFileBytes`); neither declares one. The wgpu paste notice (IMAGE-DROP-PASTE) keeps its own KiB wording.

Byte growth in `deferred-menus` (the `shell-pointer` crate, about 4.7 KB left): 64 B. `replication-history`, `reactor-turn`, `document-media`, `decl-surface` are not touched.

## Landing position

After the whole of `PDF-EDITOR-PATCH-LANDING.md` and `IMAGE-DROP-PASTE` (their last, `wgpu-native-media.patch`). Order: guest, then hosts. `git apply` from the repository root. Neither applies to the unpatched tree. Checked on copies: 25 earlier patches, then these two. `IMAGE-SHARING/image-sharing.patch` applies before or after. The layout seed script of `HOST-SUITES` step 11 was not part of the replay. A plugin needs rebuilding for the new refusals.

## Tests, smallest first

1. `bun test` `…/🧱️base/🧪️tests/🧫️fixtures/🖼️image-limits/🟦️.test.ts` (run: 13 pass)
2. `bun test` `…/🚚️handle-turn-drive/original-media-limit-notice.test.ts` (run: failed 4 of 4 before the change, 4 pass after), `original-media-refusal.test.ts` (12 pass), `🧪️tests/🛬️picked-files/🟦️.ts` (8 pass)
3. vitest: `…/📥️document-load-effects/🧪️tests/🟦️.ts` (not run: needs `vi.hoisted`)
4. `sh T/gate-run.sh ts-typecheck-host sh T/HOST-SUITES/typecheck-host.sh` (not run)
5. `cargo test -p semio-s-artifact-stdio-pdf-image-route` (through the gate; not run)
6. `semio-s-artifact-stdio-pdf-pdf17-registered-edit-tests` (not run)
7. `semio-renderer-wgpu-shell-tests-docs-3`, `semio-renderer-wgpu-shell-tests-docs-1`, then native and wasm builds of the wgpu renderer (not run)

The Rust tests were written with the code and never seen failing.

## Unproven

- All Rust.
- That a job fault's `limit` parameter reaches the notice; otherwise a person sees `{limit}`.
- That the fixed header walk agrees with real camera files (the fixtures are synthetic; libvips reads the same headers in the TypeScript test, the Rust walk was never run).
- Cancel in the middle, undo and redo, two users: **no new tests**. An existing registered-edit test covers late cancel and undo of a PNG insert; redo and two users are not covered for images.
- No third-party check of the resulting PDF images was added; the existing registered-edit tests use lopdf.
- The guest and hub halves of the sync finding, and the turn-grant row of the trace.
