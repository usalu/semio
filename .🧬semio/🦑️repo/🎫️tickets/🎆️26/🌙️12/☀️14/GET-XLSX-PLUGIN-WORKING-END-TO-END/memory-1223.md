# XLSX memory at 10,000 / 30,000 / 100,000 cells (measured 2026-12-23)

Native, program `performance_laws` of the 12:00 build (no memory cuts in it), test `benchmark_generated_workbooks`, with an injected allocation counter (`scratchpad/mem/mem.c`, books from `scratchpad/mem/gen.py`: rows of 9 numbers and one SUM with a stored value, no shared strings, no styles). Unoptimised build: sizes hold, times do not. MB = 1,048,576 bytes; live/peak are malloc sizes.

| cells | sheet XML bytes | after open: live / peak | after one edit with recalculation: live / peak | save: live / peak |
|---|---|---|---|---|
| 10,000 | 308,676 | 10.3 / 10.6 | 11.5 / 13.0 | 13.3 / 15.7 |
| 30,000 | 976,566 | 30.9 / 31.9 | 34.3 / 38.0 | 36.2 / 39.9 |
| 100,000 | 3,314,588 | 102.9 / 106.1 | 114.2 / 127.9 | 116.7 / 127.2 |

- The parsed tree is about 1,030 bytes per cell (24 allocations per cell at open). It alone misses the 60 MB live target.
- The only request of 8 MiB or more: a `Vec<CellView>` grown by doubling while the dependency index is built (`follow_sheet` -> `formula_cells` -> `row_cells`), 8 MiB.
- One snapshot costs ~100 MB at 100,000 cells; the browser guest reaching 380 MB therefore holds several such copies or encodings. Not measured here: pack encode/archive, read-back/merge, the grid window in the guest.
- Not measured: guest linear memory after opening an empty workbook.

## Copies found by reading (13:04; not measured)

Sizes are for `speed-100000.xlsx`: file 0.3 MB, sheet XML 3 MB, one parsed snapshot ~100 MB (table above).

| where | copy | size | state |
|---|---|---|---|
| folder read-back (merge) | genesis pack decoded to a second snapshot, then discarded | ~100 MB | removed in `features-large` (decodes nothing when all events are held) |
| folder read-back | local operations encoded to list their event ids | per operation | removed in `features-large` |
| archive export on save (`document_archive`, state part `files`, member envelope) | the whole history printed as operation text and discarded | zero for a fresh import; grows with edits | removed in `features-large` |
| import | archive bytes kept until assembly | 0.3 MB | kept: too small to matter |
| import | source part bytes beside the tree | 3 MB | kept: compressing them is a format change, not done |
| `XlsxMutation::encode_op`/`decode_op` | generic value tree of the operation | small: no mutation kind carries a document | not changed; it does not affect open or first save |

Hypothesis for the failed 67,108,864 byte request: the 3,081,741 byte genesis pack turned into a generic value list (`ToValue` of `Vec<u8>`, one value per byte). Capacity 2^22 times 16 bytes is exactly 64 MiB. `Effect::LoadDocument { pack, spr }` derives `ToValue`. Unconfirmed: the call that does it has not been found, and the 16 byte value size on wasm32 is assumed. An allocator backtrace or a named wasm frame settles it.

## Idle reactor slot tables (per actor, native debug build, one workbook import and close)

| table | before | after |
|---|---|---|
| staged form events (1,024 slots) | 53,805,056 B | built on first insert, 8 KiB plus one box per owner |
| extension invocations (1,024) | 21,413,888 B | same |
| instance actors (1,024) | 4,202,496 B | 16 KiB pointer table plus one box per instance |
| document backbones (1,024) | 1,851,392 B | same |

Idle probes read `resident_slots()`; the response and job tables use the same `LazySlots`. wasm32 sizes are not measured. Stage: features-large, parse-checked, not compiled. Reviewed by a29f6806373453bf7 (read, not run).

## Host typst font set

`guestslim-typst-fonts` was attached to every actor activation and no resolver asks for that name (schema leaves, canvas assets, examples and text fonts resolve repository paths). Delivery is removed in features-large; vitest with the staged files: 108 passed (109 before: the two font-delivery and no-asset cases became one), TypeScript diagnostics unchanged. The staging pipeline and its fixtures (about 80 files including hub Rust and digest fixtures) still place the unfetched file: second landing. The wgpu frame-worker generated bundle still contains the old fetcher until regenerated.

## Handover from agent a2c83bf4 (18:45): what was not written above

**Measured in the browser**
- Component limit: 512 MiB linear memory, 8 MiB stack (`.cargo/config.toml`, `wasm32-wasip2`); `memory.grow` only, so the high-water mark stays. Budget constants: `framework/modules/trace/memory` (refusal at 85 %).
- 100,000 cells (before the cuts): 380 MB 12 s after choosing the file, then `memory allocation of 67108864 bytes failed`, then the document port bind and the folder read-back report `unreachable`. That message prints the Rust layout size asked for, not a growth step: it is one allocation or doubling of exactly 64 MiB. Never reproduced natively; not named.
- merged-5 (all savings): empty 42 MiB, 10,000 cells 82, 30,000 cells 188 after open; edit and save add nothing. ad263265d60ebfbde was recording growth per guest call at 30,000 cells; not received by me.
- The 8.76 MB "activate" message was the typst font set (shell actor activation), not document data.

**Mounted memory law** (`mounted-store/memory.rs`, 100,000 cells, native, 13:58 build, without the exact-capacity change)
- Largest request on import operation, load, port bind, save, read-back and reload: 3.75-4 MiB. Peak 116-122 MB, live after load 111 MB. So native does not have the browser's large request or its peak.
- Edit: one request of 25,165,824 bytes (2^17 `CellView` of 192 B; fixed by a53907d145266fcee). About 25 MiB of the live memory after the edit was the law's own backtrace symbol cache (now not counted).
- The taps are the testing allocator's (one per test binary): run the law alone. It now prints allocations per phase.
- The refusal law (`--ignored a_load_past_the_memory_left`) first aborted in the test fixture (`folder_archive_bytes`), not in the product. The archive is now framed outside the refusal (`load_paged_archive`); not rerun since.
- A native abort leaves symbols in `~/Library/Logs/DiagnosticReports/mounted_store-*.ips`. `lldb` on the unoptimised test binary is too slow to use.
- Wasm names: the raw component of 12:36 had no name section; `CARGO_PROFILE_DEV_STRIP=none` was the proposed switch.

**Ranking by reading for 30,000 cells (146 MiB growth)**: parsed trees alive at once about 11 MiB each with exact lists (two or three); page summaries 6-12; short buffers (XML text, source bytes, pack out/back/genesis, doubling, cell views, dependency index) 15-20; fragmentation 15-30. That leaves 50-90 MiB unexplained: look for one guest call with a large step, run the same call in the mounted law (peak and allocation count); if native is small, look at wasm-only code (cabi_realloc, list lowering, retained patches).

**Compact nodes**: step 1 (exact capacities: `parse_attrs` reserve_exact, cursor scratch stack, `XmlChildren::build` shrink, exact `Vec` from value) is in the stage, never compiled; its laws are `children/tests/exact` and the 520 B/cell assert of the memory law. Binary pack decode already reserves exact counts. a29f6806373453bf7: do not build the `One(Arc<XmlNode>)` list variant as written (cached indexes and markers live on the page); see `review-data-safety-1223.md`. Byte values through `ToValue`: `bytes-boundary.md`.

## Memory per numeric cell before and after a single child in its page (19:50; type sizes from the compiler, block sizes calculated, nothing measured)

`size_of` by `rustc --emit=metadata` on copies of the types (`xlsx-work/stages/memory/out/sizes`, toolchain nightly-2026-07-20). Cell: `<c r="A1"><v>12</v></c>`, exact capacities as in the stage.

| bytes | wasm32-wasip2 | aarch64-apple-darwin |
|---|---|---|
| `XmlNode` / `XmlAttr` | 28 / 24 | 56 / 48 |
| page with its `Arc` counts: before | 40 | 80 |
| page with the single node inside | 52 | 104 |
| the same, length and height only on branches | 44 | 88 |

Heap blocks per cell. wasm32: 4 bytes of header, rounded up to 16 (wasi-libc dlmalloc, assumed from its alignment); macOS: rounded up to 16.

| | wasm32 | native | blocks |
|---|---|---|---|
| before (exact capacities) | 300 | 472 | 10 |
| single node in its page | 268 | 408 | 8 |
| and the smaller page | 236 | 376 | 8 |

- The 52 byte page falls into a 64 byte block, the 44 byte page into 48: the second change is what makes the first worth it (32 against 64 bytes per cell, 11 % against 21 %).
- Corrects the earlier estimate of 336 bytes, which took `XmlNode` as 32 bytes.
- One tree of 100,000 such cells: 29 MiB before, 23 MiB after. The browser needed about 4,900 bytes per cell at 30,000 cells, so the tree is not the main cause and this change alone does not open 100,000 cells.
- What is left per cell: the two pages 96, the node in the row 28, the attribute 32, five short strings 80. The strings go only with inline text (step 3, repository-wide).

### Independent review of the single child in its page (read, not run; first version, before the smaller page)

No data loss, wrong answer or compile error found. Slots, change ranges and explicit stacks: met. Receipts: met for allocation and release. Done since:
- array anchor: the second move of the node is now in the copied bytes (`advance`, `finish`);
- `from_vec_controlled` and its encode form charge the shrink of a source with spare room;
- new laws: sources with spare room (0, 1, 2, 3, 64, 65 nodes), funded edits between one and two nodes with lineage and page values, exclusive and shared.

Accepted: an edit within about 100 bytes of the 61,440 byte turn (`children-commit.rs`) could change from accepted to refused; with the smaller page a page grows by 8 bytes natively instead of 24, on wasm32 by 4. A list edited down to one node keeps its buffer until its next copy.
Open: the stack need of deep documents in a debug build (SQLite laws at depth 8,192 on 256 KiB); no law runs `FundedArrayAnchor`, which has no caller.

## Growth per guest call in the browser (merged-5, 23 December 20:50; first run that recorded it)

Raw data: `xlsx-work/stages/memory/out/first-3000`, `first-1000`, `first.log`. MiB of linear memory; "document" is the size of the document pack that leaves the guest.

| | 10,000 cells | 30,000 cells |
|---|---|---|
| before the import | 34 | 34 |
| reading the file (many steps of up to 1 MiB) | 38.7 | 46.6 |
| turn that sends `load-operation-document` | +19.4 -> 58.1 | +60.8 -> 107.4 |
| first `surface-visible` turn | +24.0 -> 82.1 | +80.2 -> 187.6 |
| blocks in use at the last record | 19.4 | 28.0 |
| free at the last record | 53.6 | 150.5 |

- Both jumps are temporary: after each, one free block remains. After the first it is 20,943,056 and 65,621,072 bytes, 72 bytes for every byte of the document (291,707 and 911,707) at both sizes.
- The second jump can not use that block, so the same kind of need is paid twice. Why it does not fit is not known; it may miss by little.
- The parsed trees are small: 28 MiB in use at 30,000 cells, everything included.
- Extrapolated to 100,000 cells (document about 3.1 MB): two jumps of about 210 MiB each. They, not the tree, are what reaches the 512 MiB limit.
- The document's own bytes: two blocks of 910,624 (290,624) bytes live after opening, close to but not equal to the pack. Three blocks of 1,039,376 bytes are the same at both sizes, so they do not come from the workbook.
- Not known yet: which code makes the 72 bytes per byte. It does not occur natively. Three lists of 24 byte values per byte would fit exactly; that is a guess. Job 207 lets both requests fail at 64 and 112 MiB and names their stacks.

## Both peaks named (job 207, 21:15) and what stays in memory

Stacks: `xlsx-work/stages/memory/out/trap-64.named`, `trap-112.named` (the component got only 64 and 112 MiB, so the large requests failed where they are made).
- Load turn: `Effect::to_value`, one 24 byte value per document byte, three lists (encoded, decoded, a clone in `decode_wire_effect`). Fixed in features-large by a53907 and me.
- First `surface-visible`: `snapshot_edit_source` (contract `payload-wire`) prints the whole workbook as JSON for the Source window, a tab behind Details, through two value trees. First step in features-large (`source-window`): from 16 MiB of text one line instead. A picture is printed as one number per byte there, about 72 MB for 1 MB, in any workbook; counted since 21:20.

What is in use after opening 30,000 cells (block counts of the last record and of the full dump; assignment by size, count and content):

| part | per cell | at 30,000 cells |
|---|---|---|
| one parsed tree (32, 48 and 16 byte blocks, 288 per row) | about 300 | 8.6 MiB |
| the document pack, one block of 910,624 | 30 | 0.9 MiB |
| the sheet's source text in pages of 64 KiB (17 blocks) | 35 | 1.1 MiB |
| facts, digests and row values on the pages | about 90 | 2.6 MiB |
| program, tables, texts, windows | none | about 15 MiB |

- Growth between 10,000 and 30,000 cells: 454 bytes per cell. Only one tree is alive.
- The three blocks of 1,039,376 bytes are gone in the later dump; one free block of that size remains. They belong to the first drawing, not to the document.
- At 100,000 cells about 59 MiB in use, extrapolated.

## Saving and exporting, by reading (not measured)

- The XLSX save cursor, the ZIP writer and the media frames build no value tree of the document and no list per byte.
- Effects that carry bytes are covered by the kernel change (`bytes` fields).
- Folder archive (`🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document`): every published batch asks the guest for the whole archive (`ReadDocumentArchive`). The guest copies the retained genesis pack once (`🧵️instance-root document_archive`), prints the event log, and the frame codec writes both as length and raw bytes. That is about three short-lived copies of the packed document in the guest. At about 30 packed bytes per numeric cell this gives about 9 MiB at 100,000 cells, on top of the live document; an estimate, not a measurement.
- The host then makes about three more copies (archive, encoded archive, worker message). They are outside the 512 MiB of the guest. Saves are "latest wins", so they do not pile up.
- Cost to know about: the whole archive is copied and written after every edit, not only its change. That is a matter of speed at large documents, not of the memory limit.

## Source window in parts (stage `memory`, not compiled yet)

Up to 16,384 values the source stays one text with Apply and Discard. Above that it is a tree of parts: a part of at most 4,096 values opens into its own text and is applied at its own path; a larger one opens into its members. Only open parts are printed. Laws: `🪟️details/🧪️tests/🔬️unit/📜️source-parts-laws`.

## merged-6 in the browser (job 2117, 2026-12-24 01:20)

Linear memory in MiB; it never shrinks, so each value is the peak up to that step. The booted component is 42.5 at every size. Times until the grid shows or the edit is seen.

| cells | opened | formula, number, saved | opened again | open ms | formula ms | number ms | save ms | open again ms |
|---|---|---|---|---|---|---|---|---|
| 10,000 | 82.2 | no growth | 82.3 | 2,315 | 1,232 | 649 | 7,122 | 2,328 |
| 30,000 | 64.7 | no growth | 65.2 | 2,867 | 1,205 | 650 | 7,134 | 3,297 |
| 60,000 | 89.9 | no growth | 91.3 | 4,922 | 1,013 | 620 | 7,433 | 5,416 |
| 100,000 | 123.2 | no growth | 123.3 | 7,044 | 1,046 | 632 | 7,703 | 7,679 |

Growth over the booted component per XML byte: 126 to 144 at 10,000 cells, 23 to 28 above. The 10,000-cell value is one step of 40.4 MiB on `surface-visible`, attributed to the Source window by its size and by the limit of 16 MiB, not by a trace. Bytes in use are not measured (stale start of the heap walk).

## Follow-up: 4 KiB archive ingress pages (2026-12-24, from reading, not measured)

`DOCUMENT_ARCHIVE_INGRESS_PAGE_BYTES` is 4,096 (`spr/channel/archive/ingress`), one page per guest turn when a stored document reopens. A 3 MB pack (100,000 cells) is about 750 turns; at the roughly 2 ms per turn measured on Save File that is about 1.5 s. A larger page changes the protocol on the Rust and TypeScript sides. Hashing the pack no longer takes a turn per 4 KiB (`paged-parent.rs`, parse-checked).
