# Leases transaction crate without SQLite (WP3)

Crate: semio-framework-process-lease-transaction. rusqlite is now a dev-dependency only (test oracle). `cargo tree -p semio-framework-process-lease-transaction -e normal` and the same for `semio-framework-repo-cli` show no rusqlite or libsqlite3-sys.

## Design
The TS lease layer keeps using system SQLite files, so Rust speaks SQLite's rollback-journal lock protocol on the same bytes (PENDING 0x40000000, RESERVED +1, SHARED +2 for 510 bytes) and a pure-Rust subset of the file format.
- Byte-range lock module: unix `fcntl(F_SETLK)` (macOS and Linux flock layouts), Windows `LockFileEx`/`UnlockFileEx`; a process-wide registry keyed by (dev, ino) arbitrates in-process conflicts and keeps one descriptor per inode while locks are held. Constants in its schema JSON.
- Lease-file module: read-only table-leaf parser (header, sqlite_schema, rows, overflow chains; interior pages, WAL mode, bad sizes give Invalid) and the writer of the exact 2-page initial image (written under the exclusive lock, one write plus fsync, parent dir fsync on creation). Constants in its schema JSON.
- Semantics kept: Busy/Invalid/Unavailable/Cancelled mapping, identity re-checks, queue registration, claim files, bounded catalog check (now on the parsed header and rows), `is_original_lease_header`.

## Changed, created, deleted (absolute paths)
Base: /Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🔒️leases/🗃️transaction
- changed: $base/🦀️.rs, $base/writer.rs, $base/📣️registration/🦀️.rs, $base/📦️packages/🦀️rust/Cargo.toml, $base/🧪️tests/🦀️.rs
- created: $base/🔐️byte-range-lock/🦀️.rs, $base/🔐️byte-range-lock/🧬️schema/🔣️.json, $base/📄️lease-file/🦀️.rs, $base/📄️lease-file/🧬️schema/🔣️.json, $base/🧪️tests/locks.rs, $base/🧪️tests/lease-file.json, $base/🧪️tests/byte-range.json
- ticket: /Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/lease-ts-interop-check.mjs, this report
- deleted: none (a temporary oracle example directory was created and removed; the peer is now a self-re-executing test).

## Tests (all pass)
- semio-framework-process-lease-transaction: 14 passed. New: written images open in rusqlite with integrity_check ok, same application id and identity row; rusqlite-written files (incl. overflow text, negative ints, blobs) parse identically; patched-image vectors; contention matrix (shared/exclusive in both directions) in-process and against real SQLite in a child process (the test binary re-executes itself as the SQLite peer); the original 13-case corpus now runs with child-process SQLite peers.
- semio-framework-repo-cache-custody: all pass (needs SEMIO_TEST_ARTIFACT_DIR set, as before).
- semio-framework-repo-cli lib tests filtered on "lease" (doctor grow lease test): 3 passed.
- cargo check -p ... --target x86_64-unknown-linux-gnu and x86_64-pc-windows-gnu: pass. The Windows code is type-checked only, never run; its lock sequence follows os_win.c from memory.
- Live TS interop: node v24 node:sqlite (system SQLite) via the ticket script and the lease-reader-interop worker: 10/10 checks pass (Rust writer blocks SQLite shared and exclusive, Rust-created file passes integrity_check and reads back, Rust reader coexists with SQLite shared, refused by SQLite exclusive, Rust writer refused by SQLite shared). bun is not installed, so the TS test suites were not run.

## Known gaps
- Writer refuses a resource name whose identity row exceeds 4061 bytes (no overflow writing); the reader does follow overflow.
- Closing any other descriptor of a held lease file inside the same process drops its POSIX locks (same as SQLite itself); nothing in this crate does that.
- 32-bit Linux and other unixes are a compile_error.
- Root Cargo.lock not touched here.
