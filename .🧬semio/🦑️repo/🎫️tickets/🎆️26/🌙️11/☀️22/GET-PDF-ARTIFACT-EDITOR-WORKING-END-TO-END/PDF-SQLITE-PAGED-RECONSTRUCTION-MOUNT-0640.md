# PDF relational SQLite reconstruction into octet pages

The mounted COS reader now borrows the BLOB cell through the existing typed row check and reuses the existing reconstruction quota and forwarded native allocation stage. PagedBytes::try_from_slice_controlled admits backing before writing and advances progress after each copied span. The reader no longer allocates a temporary Vec between the SQLite cell and the paged COS stream. No table or wire shape changes were needed.

The constructor preserves the cap N, the aggregate semantic byte limit, native physical allocation admission, scope-local progress and cancellation. The current synchronous relational port returns a whole PagedBytes or an error. It does not publish partially reconstructed data. This does not claim that generic actor retirement under cancellation is bounded or that the native snapshot record no longer copies.

The candidate and mounted constructor passed 13 detached Rust cases checked by SQLite (`20261228T063916110Z-55892-0hvgaf`, `20261228T063956107Z-59147-slb3y8`), covering empty, allocation denial, boundary, exact payload, max length, and cancellation before or between pages and at completion. The test substitutes actual control and page allocation. Scoped working-tree diff check passed (`20261228T063956111Z-59149-6ozloi`). Full Cargo integration and actual relational encode/decode remain outstanding. The separate current native record path still needs its own read and write tests.

A native allocation test is mounted in the shared SQLite suite (`20261228T065017259Z-55914-h8d7fa`). It checks exact bytes around page boundaries, actual allocator requests against the reconstruction ledger, refusal one byte under the measured total, and cancellation before all pages are allocated. Its scoped source diff check passed (`20261228T065035177Z-59429-hz7psx`). The test has not run. Its separate command is ready for an admitted native test slot.

[Mounted constructor regression](pdf-sqlite-paged-reconstruct-check.cjs), [neutral cases](pdf-sqlite-paged-reconstruct-cases.json), [original API audit](PDF-SQLITE-RECONSTRUCTION-PAGED-0636.md).
