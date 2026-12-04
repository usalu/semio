# Unit Wait Broker Identity

The capacity publisher previously wrote one atomic report per process ID, and an empty publication removed that same file. Two live brokers in one process therefore overwrote or removed each other’s reports. The reader is read-only: it ignores malformed, stale, future-dated, and dead-process reports, using process birth time when available; it does not delete stale files.

Each publisher now owns a random UUID for its lifetime, uses a PID-and-broker filename, and removes only its own file on an empty publication. The schema requires the identity, the reader validates filename ownership, retains the freshness and birth-time checks, and sorts same-process reports by identity. Atomic temporary files are cleaned on failure. Admission and memory policy are unchanged.

The language-neutral overlap fixture covers two publishers, updates, independent retirement, and reuse of the same publisher after retirement. The test compares the runtime reader’s rows against fixture expectations using SQLite JSON iteration and also checks stable distinct identities and filename ownership. The focused Bun suites passed: 8 tests, 55 assertions. The initial focused regression failed against the PID-only writer, including the second publisher overwriting the first.
