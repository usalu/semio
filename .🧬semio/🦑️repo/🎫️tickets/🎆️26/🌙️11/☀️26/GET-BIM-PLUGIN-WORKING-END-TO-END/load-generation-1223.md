# A whole-document write names its load (2026-12-23)

Patch: `load-generation-1223.patch`, `patch -p1 --binary -E -F0`, LAST of the history batch: history-id-guard → split-durable-group → history-copy → history-rescue → history-rescue-rest → load-failed react → load-failed wgpu → load-failed-wgpu-notice → this. Dry run on a fresh copy with that stack (T files as of 22:47): 42 files, no fail, offset or fuzz.

**Not compiled, type-checked or run** (300 MB limit). Changed `.rs` parse with `rustfmt` (before the final re-base; the edits are identical), changed `.ts/.tsx` transpiled with `Bun.Transpiler`, JSON parses.

## What it does
- `documentArchiveReplaced { archive, generation }`: the receiver counts replacements since the open.
- `localDocumentArchive { …, generation }`: the load the writer holds (0 before any). The store worker and the native actor refuse any other value (older, or one never announced) with `writeFailure.code = "stale-load"` (worded EN/DE in React and wgpu); the stored bytes stay.
- React: `FolderArchivePersistenceV1.generation` is set by `resume(generation)` after a complete merge or load and read before the program's archive. A `stale-load` status calls `refused()`: the write is owed and made again, at once only once per load (no loop).
- Schema `🔄️sync/🧬️schema/load-generation`, fixture `🏪️store/🧪️tests/🧫️fixtures/🧫️load-generation`, TS law `💻️os/🧪️tests/🧪️load-generation` (Ajv), Rust law `a_write_of_a_replaced_load_leaves_the_folder_bytes_identical` in the native actor unit tests. Existing tests and fakes updated.

## Still open
Appends (`DocumentBackbone`, `LocalMutations`, both languages) carry no generation. They add events and never replace the stored archive, and refusing them would drop unacknowledged edits across a hub reseed. So wgpu edits queued before a release can still be appended. Closing that means a generation on the native `DocumentBackbone`, tracked by the wgpu sync channel and the MCP hub relay.

## To run
- `bun test …/🧪️tests/🧪️load-generation/🟦️.ts`, and `folder-read-back`, `folder-archive-restore`, `folder-write-acknowledgment`, `config-facet-fold`, app-channel codec, worker durability tests; vitest `document-observer`, `catalog-recorder`, `natural-scope`, shell wiring; `tsc`.
- Rust law and native/sync tests.

## Crates that recompile
`semio-os-store-sync`, `-sync-native`, `-sync-wasm`, store-sync tests (1, 3), `semio-os-mcp-workspace`, `semio-renderer-wgpu-shell-vocab`, `-shell-pointer`, and everything downstream of `semio-os-store-sync` (wide). `semio-framework-replication-history` is not touched.

## Source limits (own module walk, not the repo check; limit 262,144 B)
| Crate | before → after |
| --- | --- |
| store-sync | 201,145 → 201,497 |
| store-sync-native | 199,979 → 200,610 |
| store-sync-wasm | 59,930 → 60,116 |
| store-sync-tests-1 | 244,620 → 244,665 |
| store-sync-tests-3 | 34,980 → 37,806 |
| wgpu-shell-vocab | 69,438 → 69,696 |
| wgpu-shell-pointer | 207,044 → 207,048 |
| mcp-workspace | 282,025 → 282,029 (**already over in this walk before the patch**, +4 B; confirm with the source boundary check) |

## Scratch
`load-generation-1223-base.py` (builds live + stack) and `-edit.py` (the edits) are kept here; working copies `scratchpad/generation/a` (base) and `b` (patched).
