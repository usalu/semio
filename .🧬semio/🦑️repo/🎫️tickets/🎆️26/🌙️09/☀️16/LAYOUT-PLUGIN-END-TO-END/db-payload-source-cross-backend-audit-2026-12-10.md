# DB Payload Source Cross-Backend Audit — 2026-12-10

Source-only audit; no build or test was run. The shared tree may change during the audit.

## Concrete Test Regressions

- The memory retained fixtures at 🗃️memory/🧪️tests/🔬️db-io-retained-fixtures/🦀️.rs:164 assert that DB_IO_PROCESS_WITH_WRITER_BACKING_BYTES equals process plus writer backing. Core credit-limits-and-operation-ledger now adds DB_IO_PAYLOAD_SOURCE_STATIC_BACKING_BYTES. The old assertion must include the new static release-signal allocation.
- The same fixture at lines 674–692 sums eight boxed memory tables but omits payload_sources. Memory task executor owner_backing_bytes includes that new allocation. Add the source table to both the sum and the fixture inventory; its size is distinct from the core static release signals.

## Custody And Credit

Memory pins the exact slot and generation and refuses its deletion while a source remains active. Log and SQLite admit an event-log RecordSource. That source rechecks generation and record version and rejects deletion, replacement or compaction rather than pinning a stable revision; it does not ensure the second Package pass can read retained bytes. Callers must handle stale and not describe this as a stable deletion lease. Log and SQLite retain RecordSource::key, whose admission copies the hash into a heap Vec; owner_backing_bytes counts inline Self and writer table but no dynamic source key allocations. Each source read also materializes a bounded Vec up to one 16 KiB page before copying to already reserved output; verify its transient credit and cancellation policy. Control::NONE is passed to the underlying event-log refresh/read.

The filesystem task executor explicitly rejects the three source tasks, even though payload-stage contains source sessions and a unit test; that code is not yet a mounted source route. PostgreSQL and Neo4j explicitly reject them too. Their facade open uses the default unavailable behavior. An integration requiring every backend cannot assume these currently work.

Core task kinds include all three in the 36-entry census and map them to backend, lifecycle, page output, and result cleanup. Core and driver reexports are present, static release backing is included in the process-with-writer constant, and memory executor accounts for its separate boxed source table. No exhaustive compilation or runtime result is inferred from this inspection.
