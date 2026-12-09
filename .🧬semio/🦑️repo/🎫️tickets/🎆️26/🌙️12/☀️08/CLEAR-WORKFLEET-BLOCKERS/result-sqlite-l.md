# Result sqlite-l: `database is locked` under concurrent repo commands

## Root cause
The sealed partition store (`partition.sqlite`, `withPartitionStoreV1`) opened a rollback-journal database with a one-shot `PRAGMA busy_timeout=5000` and then `BEGIN IMMEDIATE`. Every pin, adopt, release and collection serializes on it, and acquire/collect hold the lock while reading snapshot files. Under fleet load one holder outlasts 5 s, SQLite returns `SQLITE_BUSY`, and the error escaped. Worst case: `releasePartitionPinV1` runs in the `finally` of `startImplementationV1`, so a pure cleanup aborted a command whose work was done (`repo cargo ... check` rc=2; `service host start` "no start report"; `fleet collect` "database is locked"). Proof of the mechanism (old settings, holder 6.5 s): `FAILED after 5137 SQLiteError: database is locked`.
Secondary: `slot-settle` wrote Nx's own database with raw `bun:sqlite`, busy_timeout 0; `generated-inputs` swallowed busy as a lost write.

## Fix (one shared helper, no copies)
New `🧰️framework/🔨️modules/⚙️runtime/🗃️sqlite/🔒️writer/🟦️.ts` (re-exported explicitly via `📦️packages/🟦️typescript/⚙️runtime/🗃️sqlite/🟦️.ts`):
- `openSqliteSharedV1`: 200 ms busy slice, WAL, `synchronous=NORMAL`, config retried.
- `withSqliteWriteV1`: `BEGIN IMMEDIATE` (and COMMIT) retried within a deadline (default 60 s), cancellable via `AbortSignal`, progress via `onWait`; body failure rolls back.
- `retrySqliteBusyV1`, `isSqliteBusyV1`.
Callers moved onto it:
- `🏛️sealed/🔀️partition/📌️retention/🟦️.ts`: store opens shared, `withPartitionStoreV1` uses `withSqliteWriteV1` (accepts busy options), schema creation retried. `releasePartitionPinV1` now returns boolean: busy past the deadline returns `false` (the pin of an ended process is reaped by the next `livePins`), so cleanup never aborts the command.
- `🌐️remote-cache/🧶️nx/🪢️slot-settle/🟦️.ts` (raw bun:sqlite removed), `🌐️remote-cache/🪢️nx-slots/🟦️.ts` (raw bun:sqlite removed), `🔬️typecheck/🏭️generated-inputs/🟦️.ts` (shared open, retried create, one IMMEDIATE transaction).
Left deliberately: promotion lock (`BEGIN EXCLUSIVE` lock with its own bounded, cancellable poll loop and progress), resource-lease/catalog databases (must be rollback journal, busy 0 by design), cache-gc free-probe (busy 0 is the probe). Remaining raw `bun:sqlite` hits are tests or generated value fixtures.

## Test
`🏛️sealed/🧪️tests/🔀️partition/📌️concurrency.ts` (+ `📌️hammer.ts`): a process holds the store write lock 6.5 s (> old 5 s wait) while 8 processes each acquire+release 15 times; asserts no "locked/busy" and every pin released. Fails with the old code by construction (above), passes now.

## Verification
`repo test-file -- .../🔀️partition/📌️concurrency.ts .../📌️retention.ts`: concurrency 1 pass, 0 fail (7.09 s). See bottom for retention.
`📌️retention.ts`: 10 pass, 0 fail. `🪢️slot-settle/🧪️tests`: 2 pass, 0 fail.
`🔬️typecheck/🧪️tests/🟦️.ts` (covers generated-inputs): not verifiable here, fails to load with `ENOENT reading .../repo-5/node_modules/ajv` in the lane snapshot (environment, unrelated to the change).
Note: `repo test-file` took 10-13 min per run (source snapshot clone into lane repo-5 + queue).
