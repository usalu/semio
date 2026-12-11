# SQLite Typed Payload Source — 2026-12-10

The configured SQLite facade owns a bounded table of 32 exact source slots, each retaining the Event Log source and the shared release signal. Typed open admits the source, read validates the backend, slot and generation and obtains at most one DB I/O page, and close removes the exact slot. Every read and each seal turn revalidates the Event Log record; same-byte replacement, deletion and compaction fail closed. Dropped or cancelled open results signal release and are reclaimed at the next open; backend close retires each slot individually. A fresh admission is needed after stale. This is not a storage pin surviving compaction.

The neutral source-page fixture supplies byte expectations and the authored executor regression checks reads, bounds, cross-backend mismatch, dropped-owner reuse and same-byte replacement. An independent Node SQLite query matched all three byte fixtures. The Rust suite has not run; no Cargo build was started under host pressure. The public API and shared core are owned by the coordinating agent and may still be under construction.

Files: SQLite schema-and-connection, executor, task-executor, storage root imports, unit test and source-page fixture.
