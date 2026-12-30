# Replay append prefix bound

A stored valid leaf contributes at most 4,096 bytes to the existing append envelope; an invalid stored leaf contributes zero under the existing filter. If checked `prefix count × 4,096 + incoming bytes` is within the existing kind byte ceiling, the previous exact prefix sum must also fit. The common path now uses this bound and otherwise retains the exact sum. Chunk limit, overlap, inverse, format and ownership remain unchanged. The central snapshot clone remains and no replay timing claim is made.

Six neutral CSV cases cover exact boundary, above boundary, short leaves, invalid stored leaf and prefix totals. A registered Rust test calls the production helper. An isolated compile of the exact source helper passed all six cases; independent SQLite aggregation also passed. The full crate and native replay were not run.
