# Raster paged structure conversion audit

`ValidatedSnapshotRecordReceiving<T>` receives and yields the same `T`; `PagedSnapshotReceiver<RasterSnapshot>` needs a conversion owner between the received `RasterNativeDocument` and the snapshot. The nine native record structs currently derive `DslRecord`, whereas the separately declared `DslOwnedReceiving` derive emits `DslOwnedReceivingRecord` and its field cursors; retirement is a separate contract. Nested external fields also need those bounds. No compile verification of all external bounds was performed.

The ordinary graph conversion in `🚪️io/📝️text/📸️snapshot/📦️record/🦀️.rs`, lines 226–288, validates array and object ownership and increasing ordinals, groups edges, constructs intrinsic values in reverse, validates and groups the forest, constructs layers in reverse, enforces sorted parameter keys and map capacity, then checks that no value or layer remains orphaned. Image IDs are separately verified by bounded incremental hashing. `ordinary_snapshot` intentionally uses `usize::MAX`; the paged receiver must enforce its own Pack limits without silently adding a different row cap.

A safe retained implementation needs explicit phases, retained owned input and partial output, a demand before each bounded turn, no state changes when demand is denied, effect-accounted allocation and release, and paid incremental retirement after cancellation and all failures. Chunk long key comparisons and incremental image hashes. A wrapper cannot call `into_snapshot` as one paid turn: the synchronous loops, allocations, and cleanup can exceed a turn and bypass accounting despite their ordinary decode checkpoints. Do not publish a partial implementation as operational.

No production code was changed by this audit. No compile or heavy build was run.

## Incremental intrinsic work in progress

`🚪️io/📝️text/📸️snapshot/📦️record/🪄️paged-transform/🧬️structure/🔣️values/🦀️.rs` contains only the initial count allocation and per-edge ownership/order checks. The file is not connected to the receiver and is not complete: value assembly, paid error and cancellation paths, output transfer and tests are outstanding. A rustfmt check was cancelled while waiting for machine memory; no compilation was performed. It must not be used as a ready receiver.

## Intrinsic assembly progress

The draft now includes retained grouping and reverse construction for scalar, array, and object records, with a vector transfer to the forest owner. Five authored unit cases cover array and object JSON oracles, malformed order, duplicate ownership, and denied capacity; these cases have not run. `rustfmt --check` parsed the implementation and the first three tests (run 20261221T044525026Z-97485-5gpsrt); it returned 1 for formatting differences. The last two tests were added afterward. No Cargo compilation has run. The owner and forest remain unvalidated and require compilation, paid allocation/release tests, and cancellation tests before use.

The separate forest draft now references the intrinsic owner and retains it for later paid retirement; both are still work in progress. Forest review identified residual owned field drops, rejected-value custody, and unbounded key comparisons as unresolved. Do not treat either draft as production-ready.
