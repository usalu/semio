# Typecheck Errors 2026-12-08

`repo typecheck --local --all-errors` over the three files below: 3 errors before, 0 after (6 files incl. importers, 0 elsewhere).

## Errors and fixes

1. `🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧪️tests/📥️inputs/🟦️.ts(65,141)` TS2769. The test drifted: `db.query(...)` was untyped (`unknown[]`) in `toEqual`. Fix: `db.query<{path:string;digest:string},[]>(...)`.
2. `🏃️process/📦️artifacts/💾️cache/🧹️retirement/🧪️tests/🟦️.ts(191,843)` TS2339. The test used the wrong module: `encodeNativeStorageJournalLineV1` is exported by `native-build/💾️storage/🟦️.ts` (the `native` import in that test, same as lines 138/145/160), not by `storage/🧹️cleanup/♻️retirement/📋️contract/🟦️.ts` (`api` at line 191). Fix: `native.encodeNativeStorageJournalLineV1`.
3. The uncounted one: `🏃️process/🏗️build/🌡️host-capacity/🔼️upgrade/🟦️.ts(135,243)` TS2345. Code drift: `HostReasonV1` gained `"backfilled"`; `describeHostReasonV1` and the gate casts already exclude it, the upgrade cast did not. Fix: added `"backfilled"` to the `Exclude<...>` there.

## Runtime failures (all tests, not code, had drifted)

1. `📥️inputs/🟦️.ts`, 2 tests: rewritten to `withNativeBuildCargoInputsV1(options,request,body(inputs,roster),sourceWitness?)`. The `admitCargoSelectionV1` stub now records `"selection"` (and throws in the selection mode); the body receives the roster, records `"effect"` and copies `roster.inputs`. Asserted order is now writer, selection, storage, effect (the driver admits before the storage recheck); copied digests still equal the SQLite oracle; held-writer, error and cancellation assertions are unchanged.
2. Retirement suite "consumes a durable bounded journal" had four stale proofs inside one parent test:
   - Writer proofs (open lifetime and carried preparation children): `leases/🟦️.ts` `requireResourceLeaseWriterProofV1` deliberately accepts the holder or an issued descendant (covered by `leases/🧪️tests/🎟️writer`). The tests still expected the narrowed phase to be refused. Now: descendant not refused, ancestor (`control` / `incoming`) refused.
   - Cold namespace child (`race`): the second-reservation oracle replayed journal lines with `JSON.parse`, but the journal stores child paths relative to the root. Now replays with `api.parseNativeStorageJournalLineV1(line,root)` like the rest of the test.
   - Concurrent producer and parent mapping channels: `withOwnedCommandChannelV1` requires a finite control (or the new resident variant); the tests passed the infinite one. Now `routing.createRequestedIssuedResourceControlV1(control,120000)`.

## Final state

`repo typecheck --local --all-errors` on the three files: 0 errors. `repo test-file` on both test files: green.

## Typecheck cleanup

Run on 2026-12-09 with `repo capacity run --memory=2048 -- repo typecheck --local --all-errors <paths>` (the command needs explicit paths; the root-wide call prints its usage).

| File | Error | Root fix |
| --- | --- | --- |
| `host-capacity/🎫️gate/🟦️.ts` (588, 592) | `HostReasonV1` (`lent`) not assignable to the refusal reason of `tryHoldHostCapacityV1` | The refusal now carries the complete `HostReasonV1` union instead of an `Exclude<...>` subset that the function itself can return outside of |
| `remote-execution/🛰️agent/🟦️.ts` (113) | Five comparisons against reasons the narrowed union could never hold | Resolved by the complete union; the mapping to `memory` now also lists `backfilled`, which the wider union exposes |
| `scheduler/🧪️tests/⏸️pause/🟦️.test.ts` (111) | Lock holder written without the required `command` | Test passes `recorded!.command` |
| `host-capacity/🧪️tests/🛑️cancellation/👶️scheduler.test.ts`, `🗓️scheduler.test.ts` (18) | `process.platform` (`NodeJS.Platform`) is wider than `HostSampleV1["platform"]` | Platform narrowed by comparison to the three supported values, no cast |
| `scheduler/🧪️tests/🎫️submission/🟦️.test.ts` (42, 65, 70) | `class: "compile"` widened to `string` | `as const` literal |
| `unit-cache/🧵️lane/🔐️ownership/🧪️tests/🟦️.ts` (16) | Fixture `expected` is `string`, not `LaneOwnershipV1` | `verdictOf` validates the fixture text against the verdict list and throws on an unknown verdict |

Result: typecheck over the gate, agent, scheduler, cancellation tests and ownership folders passed (118 files, 0 errors). `repo test-file` on the ownership, submission, pause and cancellation scheduler tests: 4 passed, 0 failed.

Not touched (outside the reported errors, other owners): further test-only errors that appear once whole `host-capacity` and `remote-execution` folders are checked (exclusive-key, progress, head-yield, in-place-growth, system-daemons, refused-unit, token `tokenWaitMilliseconds`, beyond-host, cad-budget, offload gate, sidecar ready tests, refusal-reason, step-progress). Checking the whole library also fails on an unrelated `framework-actor-rs:typegen` exit status 1.
