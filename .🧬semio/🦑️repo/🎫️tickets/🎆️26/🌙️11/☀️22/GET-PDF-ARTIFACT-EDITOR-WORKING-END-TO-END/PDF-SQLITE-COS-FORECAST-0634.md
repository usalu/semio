# PDF SQLite stream byte forecast

The current native SQLite snapshot path runs a relational forecast before emitting its native record. COS stream forecast was flattening every paged stream to obtain a BLOB length; even a stream subsequently refused by the forecast could first allocate a full temporary buffer. The mounted writer now passes stream length to the forecast with checked extent accounting. It produces the same stream row and filter relation. Materialized relational projection borrows empty and one-page values, and still flattens multi-page values when it must emit a contiguous BLOB under the current storage schema.

The old exact-method control observed unnecessary flattening in `20261228T063333647Z-26370-uu9825`. The updated COS writer, projection methods and byte forecast compiled detached and passed 12 cases in `20261228T063415186Z-30224-5rosna`, against an independent byte ledger and stream checksum. The cases include zero, both sides of 4,096, 786,469 bytes, exact budget and one byte short, and borrowed or flattened owned rows. Scoped diff check passed in `20261228T063415186Z-30225-hu99t1`.

The regression substitutes the database writer and PagedBytes storage to observe flatten calls and cells. It does not measure bundle performance, change the on-disk projection, or replace the separate native record route. The detached SQLite page storage candidate and exact projection map describe the remaining large-copy work.

Additional verification: a real SQLite engine agreed on all twelve byte expectations in `20261228T063551843Z-38746-4a07la`. The artifact graph mounts the number and COS modules from separate crates. The `insert_cos_stream` method is public to that consumer (`20261228T064303237Z-75896-ptp9hi`).

[Exact method regression](pdf-sqlite-cos-forecast-check.cjs), [neutral cases](pdf-sqlite-cos-forecast-cases.json), [native projection map](PDF-SQLITE-PAGE-INTEGRATION-0630.md).
