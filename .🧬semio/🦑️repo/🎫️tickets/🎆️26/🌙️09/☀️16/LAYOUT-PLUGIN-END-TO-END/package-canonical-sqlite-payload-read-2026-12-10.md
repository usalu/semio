# Package Canonical SQLite Payload Read — 2026-12-10

The configured SQLite facade currently opens semio_framework_event_log::LogStore, including in-memory operation; it has numeric event-log tables and no SQLite connection, SQL table, incremental BLOB or descriptor-based SQLite owner. Payload records use table 3 and a BLAKE3 key. The limit is 496 KiB (507,904 bytes). PayloadGet staged a complete value before read_stage_step enforced this limit.

LogStore::View::read performs physical range reads, but a View is scoped to the store mutex and refreshing index. Its exposed Entry lacks persistent physical identity; delete and same-hash recreation and compaction can change the underlying source between turns. Establishing safe resumable source ownership requires an event-log generation/record identity and physical retention protocol, including cross-process compaction and cancellation retirement.

The connected predecessor checks the recorded length under the same view before allocating the full value in the common loader used by PayloadGet. It also covers snapshot, index and catalog reads through that loader. The neutral fixture specifies zero, exact-limit and one-over-limit cases. The new Rust test inserts actual event-log records and calls the real loader. The implementation still stages allowed values and does not provide retained package sources.

An independent Python standard-library sqlite3 in-memory table reproduced the three fixture lengths and acceptance boundaries. This is a boundary oracle, not evidence that the actual backend uses SQLite. No Rust test or build was run due to the instruction to avoid heavy builds under host pressure; the test was authored before the fix but its red and green runs remain unverified.
