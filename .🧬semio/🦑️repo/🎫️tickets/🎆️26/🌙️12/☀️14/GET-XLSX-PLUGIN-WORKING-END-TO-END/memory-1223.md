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
