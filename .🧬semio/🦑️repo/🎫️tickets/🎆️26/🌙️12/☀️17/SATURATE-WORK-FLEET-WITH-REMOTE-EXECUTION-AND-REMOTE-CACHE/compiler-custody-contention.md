# Compiler partition custody contention (2026-12-19, g1-server)

## 1. Symptom and findings

`Compiler partition custody refused: Unavailable(LeaseTransaction)` on g1-m17 and g1-m13 (see `play-remote-cargo.md`, section 4). The lease store is not SQLite-driven here: `🔒️leases/🗃️transaction` (Rust) speaks the SQLite lock protocol by hand (byte-range locks, queue tickets and claim files per reader). `LeaseTransaction` is the catch-all `Unavailable` of that crate, and `repo cargo` custody (`🔒️custody/request.rs`, `Queue::with_read`) turned every `Unavailable` into a refusal. Found by reading, then by a stress test; the original failures were not reproduced on a worker (no worker logs of the refusals exist), so the causes below are the ones the code can produce under two sessions of one host:

1. `lease_file::header` answered `Unavailable` for a zero-length file: a peer that had just created an admission or resource file (create, then initialise under its exclusive lock) made every concurrent reader fail instead of wait. Now `Busy`. A file left empty by a crashed creator is repaired by `ensure` (`writer.rs`), which used to skip existing files.
2. `turn.rs::observation` mapped every workspace error except `Cancelled` to `Unavailable`, including `Busy` and `Conflict` (a peer's ticket row rewritten or removed while the queue was scanned). Now `Busy`.
3. `QueueRegistration::close` failed with `Unavailable` when the peer's sweep had already removed our ticket or claim file. The close is now idempotent for a missing own file, and the custody treats a transient close refusal after the body ran as a notice. Before, a build that had run for minutes (p-15 on g1-m13) lost its result to exit status 2.
4. Any remaining transient `Unavailable(lease-transaction)` while registering or waiting for the grant is retried by the custody queue with bounded exponential backoff (10 ms doubling to 500 ms, 120 s budget, progress notice every second, cancellation honoured; other refusals stay final). Declared in `🔒️custody/contention.json`.
5. `with_compiler_custody` (`🛤️session/🦀️.rs`) keeps the exit code of the command when only the release refuses with `lease-transaction`, and prints the bilingual `custodyReleaseContended` notice (`🛤️native/🧬️schema/🔣️.json`) instead of reporting exit 2.

## 2. Tests

- `🔒️leases/🗃️transaction/🧪️tests/contention.{json,rs}`: 8 threads x 8 rounds of publish, grant, hold, close on one resource; every grant is checked against a real SQLite peer process (`Peer`, exclusive writer must be `busy`); no refusal may be anything but `Busy`. Passed (9 passed, 0 failed: contention, queued, locks, lease-file patch vectors).
- `lease-file.json` case `empty` now expects `busy` (was `unavailable`).
- `🔒️custody/🧪️tests/contention.{json,rs,-oracle.py}`: backoff schedule and final-versus-transient refusals; the Python oracle recomputes the schedule from `contention.json` (agrees). The Rust test is written but NOT RUN: `semio-framework-repo-cache-custody` tests do not compile because `products_retirement.rs:183` includes the missing `🧪️tests/products-backing.json` (already tracked by ticket `☀️19/REPAIR-SEMIO-FRAMEWORK-REPO-CACHE-CUSTODY-TEST-BUILD`). Run it after that repair: `repo cargo --language=en --store=shared --configuration=prototype -- test -p semio-framework-repo-cache-custody --lib contention`.
- The stress test was only run after the fixes; I did not run it against the old code, so it is not proven to reproduce the original refusal.

## 3. Rollout

Promoted (`SEMIO_REPO_SEAL=promote ... repo doctor --only=tools`, sealed `f5d574b45892`, later superseded by `ebe107f40d12` of other agents). A native binary containing `custodyReleaseContended` exists (`~/.local/share/semio/repo/g/2ad85c22.../repo`, built by a concurrent `repo-mcp:install`; my own `repo run repo-mcp:install` is queued behind that install). `repo fleet collect --what=implementation` and `implementation-refresh` ran on the idle workers g1-m03, m07, m11, m20 only (7 builds were executing on others; they are not refreshed so no running build is cut). Workers still to take it once idle: m10, m13, m14, m15, m16, m17, m02. m20 is rebuilding its repo-mcp stage; m06, m16, m21, m22 are in native stage (their own faults).

## 4. Verification

Two concurrent `repo fleet run --on=g1-m11 cargo check --lib 🧰️framework` (`two-sessions.sh`, outputs `🗑️generated/custody/two-{a,b}.out`): see section 6 for the result; until a slot opens the scheduler answers `queue-timeout` (the fleet is saturated by the play drivers).

## 5. Hub `Cargo.lock` reported stale on workers

Cause (measured): the hub lock depends on every member manifest (365) and on the path-dependency manifests under `🧰️framework` (the manifest closure reached from `🌎️hub/Cargo.toml` by `path =`, `members` and `workspace =` is 5373 files). The `cargo build` pins cover only `🌎️hub/Cargo.toml` and `🌎️hub/Cargo.lock` (`pins.workspaceFiles`), so a worker whose replica lags on any other manifest passes the pins and then fails `--locked`. On the coordinator the lock is consistent (my check of all 365 members against the lock: names, versions, dependency sets agree, `pack` is only an alias of `semio-framework-pack`), which is why `update --workspace` changed nothing. Not caused by `update --workspace`, and manifests such as `🌎️hub/🏗️bootstrap/📨️document-routes` and `🧰️framework/Cargo.toml` are edited by others after the lock was written (hub lock mtime 12:50).

Not fixed (design needed): per-file pins cannot carry 5373 entries (limit 64, request size). Follow-up: a closure-digest pin (requester hashes the sorted manifest closure, the worker waits for the replica to reproduce the digest, then refuses `base`), schema-first in `pins.workspaceFiles` and `awaitCheckoutRevisionV1`. Interim: the driver already refreshes once and retries on another worker.

## 6. Open

See the end of this file for the final concurrent-check result.

### Result at 19:25 CET

The concurrent verification did NOT complete: every attempt on g1-m03 and g1-m11 was declined with `queue-timeout` (scheduler saturated by the play drivers: 7 executing, 39 `fleet run` clients). The retry loops (`two-sessions.sh`, up to 40 tries each, 900 s budget per accepted run) may still be running; if one is accepted, read `🗑️generated/custody/two-{a,b}.out` for the lines `accepted by` and `building in lane` (both reaching the lane step means both passed the custody step). Not yet done: refresh of the busy workers, the custody crate test run, the closure-digest pin for the hub lock.
