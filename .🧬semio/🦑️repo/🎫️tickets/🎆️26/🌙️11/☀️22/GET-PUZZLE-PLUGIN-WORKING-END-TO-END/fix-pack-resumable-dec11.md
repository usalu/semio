# Resumable Pack for the 3D and 5D import (Dec 11)

## Cause
`Puzzle3dImportSnapshotWork::step` packed the whole document in one `ArtifactPack::encode_pack` call (17.5 ms in one step, debug build). 5D had the same single-step Pack stage. The framework had no resumable encoder for the canonical document: `BorrowedPackDocumentCursor` only writes canonical codec1 (deflate) through the retained native-snapshot effect machinery and cannot be driven from a command work step.

## Design
- `ResumableDocumentEncoder` (`🧰️framework/🔨️modules/🎒️pack/🌱️value/⏳️resumable-document`) is a step-wise twin of `encode_document`, built from the same helpers so the bytes are equal. Stages: symbol discovery per field and per table row run, seal (symbol table and writer), body per field and per table column and row run (runs are multiples of 8 rows so bool bitmaps concatenate), document frames one per step, finish.
- Shared helpers refactored out of the whole-document path: `sealed_symbols`, `walk_table_rows_for_symbols`, `table_columns`, `encode_table_head`, `encode_table_column_head`, `encode_table_column_rows`, `encoded_field_ids`.
- `store::ResumableSnapshotPack::new::<T>(record)` wraps the result in the artifact envelope (native-snapshot registry).
- 3D and 5D `io::binary::snapshot` gained `Puzzle3dPackRows`/`Puzzle5dPackRows` and `pack_work(head, rows)`. The `Rows` stage projects every converted row straight to its record form; the head snapshot no longer holds rows. The `Pack` stage steps `packing.step(grant items, !should_yield)` until complete. Table keys are the derive's kebab-case field names.
- Law tests (pack-record unit tests): resumable bytes equal `encode_document` at step sizes 1, 3, 8, 64 and 100000 with both `more` answers over tables of 0, 1, 37 and 200 rows with sparse text and bool columns; a 200-row table needs at least 25 steps at 8 rows; the output decodes.

## Results
- 3D `a_large_import_streams_in_funded_turns_and_equals_the_cold_decode`: compiled and ran. Pack step is now 5.4 ms at most (was 17.5); Head step 3.8 ms; no other work step exceeded 2.5 ms. Worst turn 26.3 ms before, 14.9 to 21 ms after (machine load average about 11, so the numbers are inflated).
- The law still fails. All remaining turns above 8 ms are the last 8 turns of the import (turn index 4452 to 4459): about 8 to 9 ms of host maintenance plus 3 ms of publication each, while the work step and the work close step stay under 2.5 ms. They follow the Load effect, so they are the host's document replacement (decode of the packed document and retirement of the replaced one) in 256-item grants, outside this work. Not fixed.
- 5D `the_largest_importable_example_imports_inside_the_step_budget_and_equals_the_cold_decode`: compiled with the resumable Pack and ran. It fails the total time budget before the equality assertion (`import5d bytes=205700 best=12.14s turns=5877 worst_turn=30.9ms`, line 281), caused by parse turn count, which belongs to the JSON grammar cursor work. Pack-related correctness (equality with the cold decode) is therefore not yet exercised in 5D; in 3D the same assertion order reaches the ceiling failure only.
- Encoder law tests: `semio-framework-pack-record --lib resumable` does not compile its test target because of unrelated existing errors (`📖️record-decode/🦀️.rs:499`, `🚪️document-codec/🦀️.rs:270`: `RetainedWorkPoll` has no `unwrap`, helper signatures changed). The laws have not run. The library itself compiles (3D and 5D runs built it).

## Open
- The post-Load host turns need their own grant or yield bound in the host replacement path (not import work). Measure with host-side timers before changing the 256-item settle grant (lowering it multiplies parse turns against the 16 384 budget).
- The finished head and the pack encoder are plain fields of the work and drop inline on close; no close step exceeded 2.5 ms.

## Touched files
- `🧰️framework/🔨️modules/🎒️pack/🌱️value/🦀️.rs`, `⏳️resumable-document/🦀️.rs`, `🧾️canonical-forms/🦀️.rs`, `🧮️table-soa/🦀️.rs`, `📝️record-encode/🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs`
- `🧰️framework/🔨️modules/🎒️pack/📦️packages/🦀️rust/🦀️.rs`, `🧰️framework/🛍️products/💻️os/🔨️modules/🎒️pack/🌉️bridge/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🦀️.rs`, `📦️codec/📸️native-snapshot/🦀️.rs`, `📦️codec/📸️native-snapshot/⏳️resumable-pack/🦀️.rs`
- 3D: `🚪️io/💾️binary/📸️snapshot/🦀️.rs`, `✏️editor/🧵️retained/🎬️action/📥️import-snapshot-work/🦀️.rs`
- 5D: `🚪️io/💾️binary/📸️snapshot/🦀️.rs`, `✏️editor/🧵️retained/📥️import-snapshot-work/🦀️.rs`
- Instrumentation (step guard, host turn phase timers) was removed again.
