# Host capacity: whole directory green (2026-12-05)

Scope: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`, all 115 test files (`*.test.ts` and `🟦️.ts` under `🧪️tests`), run one by one as plain pinned bun (`bun test ./<file>`). Python oracles ran with the locked interpreter (cpython 3.14.4 of the tool store, bound as `SEMIO_TEST_PYTHON_BINARY`).

Result: before 14 files red, after 115 of 115 files green (765 passing tests). `repo --help` works.

## Per suite (pass/fail, before to after)

| Suite | Before | After | Cause | Fixed in |
| --- | --- | --- | --- | --- |
| `📏️decision/🧪️tests` | 1/1 | 2/0 | Unit growth of a live parent must be served by physical memory beyond an exhausted budget (new test, Rust mirror already had it, TypeScript not) | production |
| `♻️pid-reuse` | 2/1 | 3/0 | Identity law: a record without creation time never proves a holder dead; the test grants had no `startMs` | test |
| `🔐️ledger-update` | 3/1 | 4/0 | same | test |
| `🚪️gate` | 30/5 | 35/0 | lock holder identity (production), grants and waiters without `startMs` (test), duplicate `LockOwner` schema entry; the two marker tests only failed after the lock test timed out | production, test, schema |
| `🧭️liveness` | 1/2 | 2/0 | the test extracts `withHostCapacityV1` and runs it with a port list; the function now calls `requireDirectoryCapacityWriterV1` | test |
| `🪧️wait-notice` | 15/1 | 16/0 | dead holder without `startMs` | test |
| `🪤️foreign-row` | 4/1 | 5/0 | dead holder without `startMs` (the schema fingerprint failure of the earlier report was already gone) | test |
| `🦀️cargo-grant/🟦️.ts` | 14/3 | 17/0 | test Python lacked `tomllib`; the locked Python passes | environment |
| `🦀️cargo-grant/lock-command` | 0/1 | 1/0 | `cargoFrozenLockCommandV1` now means `--locked --offline` (own test `🧊️frozen`); this older test described the offline lock classification | test |
| `🛤️lanes`, `🧾️reservations` | 5/1, 4/1 | 6/0, 5/0 | need the managed Python binding | environment |
| `🛡️warden/🧪️tests/🟦️.ts` | 72/8 | 80/0 | see below | tests |
| `🛡️warden/🧪️tests/🚨️swap-churn` | 3/1 | 4/0 | resume needs a suspension of `resumeCalmSeconds` | test |
| `⛓️hold-and-wait` | 17/0 | 17/0 | stayed green by moving three fixtures (see below) | fixture |
| `💿️leaked-images` | 4/1 | 5/0 | wall-clock bound of 140 ms, failed once under machine load, green on rerun; not changed | none |
| `🌤️followup`, `📐️estimates` | green | green | already fixed by other edits | none |

## Triage and decisions

### Production changes (intended behaviours kept, the missing one added)

1. `📏️decision/🟦️.ts`, `fits`: `costObserved<=freeObserved&&(isGrowth(waiter)||costBudget<=freeBudget)`. The unit growth of a live parent (label `unit-growth:<grant>`) is bound by the physical room only, as in the Rust mirror (`📏️decision/🎫️queue/🦀️.rs`, `self.growth||`). A plain request of the same size still waits at the exhausted budget. The older hold-and-wait simulations assumed growth is bound by the budget too; with the physical room alone the deadlock they model needs a host that is physically short, so their fixtures now put 4096 MB (the interactive reserve) in `foreignMegabytes`, which makes the physical room equal the budget room and leaves every expected timeline of the independent Python oracle unchanged (`⛓️hold-and-wait/🧫️fixtures`, three scenarios).
2. `🎫️gate/🟦️.ts`, `takeLock`: the lock owner text is `pid:time:id` and carries no creation time, so the liveness of a dead lock owner is the existence of its pid (`processPidExistsV1` of the identity module); `alive(pid)` returns true for an unknown start since the identity change ("missing creation time never proves a holder dead", a deliberate, tested law of `🔖️identity` that I did not touch). Pid reuse of a lock is still bounded by `lockStaleMilliseconds`.
3. `🧬️schema/🔣️.json`: two `LockOwner` definitions existed (JSON duplicate key, the last silently won). Removed the first (the second has the description and the stricter pid).

### Test changes (the test was stale against an intended behaviour)

- Identity law (`♻️pid-reuse`, `🔐️ledger-update`, `🚪️gate` dead grant and stale waiter, `🪧️wait-notice`, `🪤️foreign-row`): every writer records `startMs` (schema `ObservedTree`, `Grant`, `Waiter`), so the fixtures of dead holders now carry one; the other tests were never relying on its absence.
- `🧭️liveness`: ports of the extracted function gain `requireDirectoryCapacityWriterV1`.
- `🦀️cargo-grant/lock-command`: `frozen` column asserted with `cargoOfflineLockCommandV1` (its SQLite oracle is exactly update/generate-lockfile with `--offline|--frozen`); `cargoFrozenLockCommandV1` keeps its own test `🧊️frozen`.
- Warden (intended behaviours of the victims and backpressure report and of the compressed-memory law):
  - `quickPolicy` gets `resumeCalmSeconds:0` and `victimDeficitBasisPoints:0` (the mounted tests use millisecond ticks and 1 MB `sleep` children; the 20 s calm and the 10 % of the deficit floor are the production numbers, pinned by `🦺️victims-and-backpressure` and the fixtures).
  - Compressed memory counts only at critical pressure or while it grows (`🗜️unowned-compressed`, `🧘️healthy-paging`): `swap and compressed depth` and `the alarm names a deep swap` use critical pressure or `compressedGrowthMegabytesPerMinute`, and the two "sticky compressed counts with swap-out/low memory" lines now assert that it does not count alone and does with growth.
  - Graph service: `service host run` is a service and never claimed, ended or signalled, also without a claim; the test asserts that and keeps a control tree whose launcher is no service (it is ended).
  - `bun --eval` worker of a granted repo command: the table simulation now reflects `SIGSTOP`/`SIGCONT` in the `stopped` flag (before, the same subject was "suspended" every tick, so the new flap rule cancelled it, an artefact of the simulation).
  - `🚨️swap-churn`: the resumed subject has been suspended for `resumeCalmSeconds`.

## Files changed

Production: `🌡️host-capacity/📏️decision/🟦️.ts`, `🌡️host-capacity/🎫️gate/🟦️.ts`, `🌡️host-capacity/🧬️schema/🔣️.json`.

Tests and fixtures: `🧪️tests/♻️pid-reuse/🟦️.ts`, `🧪️tests/🔐️ledger-update.test.ts`, `🧪️tests/🚪️gate/🟦️.ts`, `🧪️tests/🧭️liveness/🟦️.ts`, `🧪️tests/🪧️wait-notice/🟦️.ts`, `🧪️tests/🪤️foreign-row/🟦️.ts`, `🧪️tests/🦀️cargo-grant/lock-command.test.ts`, `🧪️tests/⛓️hold-and-wait/🧫️fixtures/🔣️.json`, `🛡️warden/🧪️tests/🟦️.ts`, `🛡️warden/🧪️tests/🚨️swap-churn/🟦️.test.ts`.

## Not verified

- The Rust mirrors were not compiled or run (no change to Rust: the TypeScript now agrees with `queue/🦀️.rs` on the growth rule).
- Other suites outside host-capacity (scheduler, snapshot, repo CLI) were not run.
- `💿️leaked-images` stays timing-bound (140 ms) and can fail on a loaded machine.

## Follow-up: `startMs` required (coordinator request)

Every grant and waiter now carries the creation time of its holder, so a dead holder or a reused pid is always provable.

- Schema (`🧬️schema/🔣️.json`): `startMs` is required in `Grant`, `Waiter` and `GrantOwner` (foreign rows without it are judged by heartbeat age only); descriptions say so. `Protocol.grantFormat` 3 to 4 (the fingerprint test demands it for a changed `Grant`); fingerprint of format 4 recorded in `🧪️tests/🪤️foreign-row/🧫️fixtures`, whose "newer" row is now format 5 and whose "current" rows format 4.
- TypeScript writers: `holderStartV1` (`🎫️gate/📖️status/🟦️.ts`) now always returns `startMs` (own identity or `processIdentityForPidV1` of the pid the record is written for; throws for a gone process); the types `HostGrantV1` and `HostWaiterV1` require it; the upgrade and growth waiters (`🔼️upgrade/🟦️.ts`, two places) copy `startMs` of their grant.
- Rust writers: the admission row and waiter already wrote `startMs`; the reader `rows::process` (`🎫️gate/📋️rows/🦀️.rs`) now rejects a row without it; test data of `🧪️tests/🔑️exclusive-key/🦀️.rs` carries it.
- Fixtures and tests updated: decision fixture hand cases (`cases`, `rampCases`; the generated `corpus`/`rampCorpus` are the oracle's output and stay without it, they are evaluator inputs, not records), `🧭️liveness`, `🤝️handover`, `🎚️elastic-reservation`, `📉️elastic-curve`, `🔏️fence`, `🔼️upgrade/*`, `🧾️blockers`, `⚓️boot-anchor`, `🚪️gate`, `🪤️foreign-row`.
- Also: `🛡️warden/🧪️tests/🧱️containment` broke by a concurrent warden change at 22:19 (a volume that cannot grow is a swap-free danger only while the host is stressed): the test case now sets pressure warn and swap-out.

Result: all 115 host-capacity files green except the load-bound `💿️leaked-images` timing assertion (140 ms) which fails when the machine is loaded and passes alone.

## Scheduler directory (plain bun, 21 files)

19 green. `🛫️single-flight/🟦️.ts` 15 of 16 (needs `SEMIO_TEST_ARTIFACT_DIR` of `repo test-file`, as before). `🏋️soak` and `🚇️writer-contention` could not run plain: the live warden ends their unadmitted `bun test` trees at level danger (alarms `cancel` reason `unadmitted`, exit 143); they need a capacity grant (`repo test-file`), not run here.

## Follow-up: rows of format 3 after the format bump

The bump 3 to 4 turned every live row of format 3 into a "foreign" stand-in charged at its declared size (7 rows, 6435 MB, pid 540 the idle MCP grant at 768 MB), although these rows are valid current grants (writers of format 3 already wrote `startMs`).

Fix (reader only): `liftPreviousFormatGrantV1` in `🎫️gate/📖️status/🟦️.ts` (`readGrants`): a row of format `grantFormat-1` that validates as a `Grant` is read as a current row (observed and idle-charge rules apply); one that lacks `startMs` gets it from the process table; a dead pid or a pid started after the admission releases the row. Rust mirror in `🎫️gate/📖️status/🦀️.rs` (`grants`), not compiled (the cargo check is still queued). Test: `🧪️tests/🪤️foreign-row` (live row with and without recorded start, dead pid, reused pid).

Live charge, same 9 grants: before 6435 MB for the 7 older-format rows (8227 MB reserved in all); after 5873 MB for them (pid 540 charged 256 MB, the run-many grant 462 MB, the others in full), 7665 MB in all. `repo capacity status` no longer lists any "older format" row.
