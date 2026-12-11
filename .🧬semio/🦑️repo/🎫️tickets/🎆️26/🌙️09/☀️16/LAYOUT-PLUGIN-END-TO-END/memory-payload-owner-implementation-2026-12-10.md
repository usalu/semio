# Memory Payload Owner Implementation — 2026-12-10

The memory payload owner now carries a checked, monotonic generation assigned under the payload mutex. Duplicate puts preserve the existing generation. The get cursor records its initial slot and generation and validates the slot, hash and generation under the payload mutex for every page and every seal step. The mutex stays held through the terminal result decision. A deleted or recreated owner fails with NotFound; the existing operation close path clears its cursor and retires pages.

A direct executor-step regression pauses after copying the first page, performs delete and same-byte put through the real memory storage driver, then checks the stale get fails and a fresh get succeeds. This test was authored before the implementation; its execution has not yet been verified. The remote-only repo test-file request returned no-idle-machine without running. The host dry run selected the complete memory crate library suite, so no local build was started under host pressure.

Files changed:

- `🗃️memory/🧩️memory-executor-types/🦀️.rs`
- `🗃️memory/📨️memory-task-executor/🦀️.rs`
- `🗃️memory/🧪️tests/🔬️unit/🦀️.rs`

Paths above are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🛢️db/🗄️storage/`. Further required coverage remains: independent SQLite/source fixture, duplicate-put and delete/seal interleavings, cancellation, and ledger recovery. No test pass is claimed.

## Shared Fixture and SQLite Oracle

The shared fixture `🧪️tests/🧫️fixtures/🪪️payload-owner/🔣️.json` contains six expected outcomes. The real Rust executor-step regression consumes it and checks the actual slot and generation before and after each mutation; it closes the partial operation and writer and verifies a fresh get through the driver. Its cancellation vector invokes the executor close hook directly, not the driver's cancellation path. A separate Rust test sets the counter to `u64::MAX` under the payload mutex, checks duplicate put remains valid, and expects a new payload to fail before insertion. These Rust tests have not run.

The ticket script `memory-payload-owner-sqlite-oracle.mjs` consumed the same fixture using an independent in-memory SQLite table and AUTOINCREMENT identities. It returned the six expected outcomes: stale, stale, success, stale, stale, cancelled. This is a SQLite ownership model, not an execution of the repository's SQLite backend; it does not model Rust's unsigned counter exhaustion or page-credit accounting.

## Lock, Capacity and Test Route

The get locks operations then payloads, and retains the payload guard across `seal_retained_step` and construction of the successful result; every yielded seal re-enters the validation. Put locks operations then payloads. Delete locks retired pages then payloads and does not acquire operations. Operation close locks operations then retired pages. The reviewed paths have no reverse edge from payloads to operations or retired pages. The checked increment is computed before retaining input or changing the slot; duplicate put bypasses it. Actual concurrent lock scheduling and ledger recovery have not been tested.

The `repo test-file --dry-run` route selected `repo cargo --store=shared --configuration=prototype -- test -p semio-os-kernel-db-storage-memory --lib`, with no Cargo-selection environment variables supplied by this invocation. Focused library test names are `tests::payload_get_preserves_exact_owner_across_steps` and `tests::payload_generation_exhaustion_preserves_existing_owner`; selecting either requires a separate filtered Cargo invocation. The remote-only test-file request found no idle machine; no local Cargo build was started.

Additional files: `🧪️tests/🧫️fixtures/🪪️payload-owner/🔣️.json` (relative to storage root) and `memory-payload-owner-sqlite-oracle.mjs` in this ticket.
