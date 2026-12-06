# Snapshot door: `outcome` undefined crash

## Symptom
`repo cargo --store=shared ...` died with `undefined is not an object (evaluating 'outcome.kind')` in `snapshotDoorV1`.

## Root cause
`withBuildCapacityV1` (host-capacity) routes a `cargo` command through the single-flight scheduler (`runScheduledInvocationV1`). When another agent already runs the identical shared invocation, this process only joins it (`shared: true`, `exit: "ok"`): the `work` callback never runs here, so the local `result` stays `undefined`. The code ended with `return result as T`, a cast that hid the `undefined`. The snapshot door wrapper added a second lie (`body as never`, `as Promise<SnapshotAdmittedV1>`).

Other paths (non-ok shared exit, abort) already throw; only the joined path resolved without the callback result.

## Fix (final)
- `host-capacity/🟦️.ts`: `withBuildCapacityV1` now returns `Promise<T|BuildCapacityJoinedV1>`; the joined answer is a typed member of the return type (`{kind:"joined",exit,jobId?,ticket?}`), so every caller that uses the result must narrow it. A joined run no longer throws `sharedFailed`: its real exit travels in the answer. Helpers: `isBuildCapacityJoinedV1`, `buildCapacityJoinedExitV1` (ok 0, cancelled 130, otherwise 1), `reportBuildCapacityJoinedV1` (prints job id, exit and, on failure, the failure notice, en and de, and returns the exit code), `requireRanHereV1` (for commands that cannot join: a joined answer throws a bilingual error).
- Callers handled explicitly: `📜️script.ts` and `⌨️command/🏃️invocation` set `process.exitCode` from the report; `🕸️graph/📥️load` and `🚀️bootstrap` use `requireRanHereV1`; the snapshot door returns the report's exit code (`SnapshotAdmittedV1` includes the joined type; no `never` casts).
- `🗓️scheduler/🧬️schema/🔣️.json`: new text `sharedJoined` (en, de).
- Scheduler record (schema-first, `🗓️scheduler/🧬️schema/🔣️.json`): the `completed` event and the finished record carry `code` (integer 0..255) and `output` (string, the directory the run wrote its generated output to). `ScheduledResultV1`, `ScheduledOutcomeV1`, `SchedulerTicketStateV1`, `InvocationWorkResultV1` and `runScheduledInvocationV1` pass them on; a failing work reports the `code` its error carries (`failureCodeOfV1`, as `SharedCommandExitV1` does). `withBuildCapacityV1` records the process exit code and `SEMIO_TEST_ARTIFACT_DIR` of the run, so a joined caller exits with the real code and the report prints it and the output location (`sharedOutput`, en and de). A run whose error carries no numeric code is reported as exit 1.

## Lane-lock test (pre-existing, fixed)
`a lane another live command holds ...` failed before this ticket's change. Root cause: `processHolderAliveV1` (identity module, changed by another agent) treats a holder record without a creation time as alive, never reclaimable. The test planted `dead.lock` with an owner only; real lease writers always record `started-at`. The fixture now records a `started-at` too, so the dead owner (pid 999999) is reclaimed. The snapshot tests pass 43 of 43.

## Tests
- snapshot door: joined `ok`, `failed`, `cancelled` end with 0, 1, 130, no capture, en+de notice with the job id.
- single-flight: a joined success resolves `{kind:"joined",exit:"ok"}`; a joined failure resolves `{exit:"failed"}` with exit code 1 and the en+de failure notice.
- Not caused by this change: single-flight "two launchers ..." (expects `{exit,shared}` but the scheduler now also returns `ticket`), "Cargo fingerprint worker" (needs `SEMIO_TEST_ARTIFACT_DIR` natively), host-capacity "optional disk recovery leaves the capacity queue" (disk recovery path, no cargo).

## Follow-ups of the second round
- "two launchers ...": the scheduler outcome intentionally gained `ticket` (merged jobs answer per ticket); the expectation now matches it (`toMatchObject`).
- "optional disk recovery leaves the capacity queue": someone added a new `maintenance` operation with `prerequisite: true` to `🔣️policy.json` (uncommitted; an admission test requires that for ordinary maintenance). A prerequisite is admitted whatever the free memory, which defeats an `immediate` request. Root fix in `admitBuildCapacityV1`: an immediate request is never a prerequisite, so the optional deferred collector declines when memory is short while ordinary maintenance stays a prerequisite.
- "completed work wakes a sleeping heartbeat": the heartbeat sleep never received the wake signal (pre-existing, same at HEAD). `runScheduledV1` now aborts a wake signal when the work ends and passes it to `sleep`.

## Third round
- Single-flight key: at HEAD the TypeScript key and the Python oracle agreed on `label#<12 hex>@<16 hex>`. Another agent changed the oracle (uncommitted, with `key-identity.json` fixtures and a Rust identity package) to `label#sha256(json([normalized, fingerprint]))` in full, so two fingerprints can never share a key through a truncated prefix. That is deliberate and the better design; the TypeScript side was the stale one. `scheduledKeyV1` now matches (the oracle stays stdlib-only). `runScheduledInvocationV1` also takes `fingerprint` as `string | (() => string)` and calls it only for a new submission (the new `fingerprint-demand.test.ts`).
- `startMs` is deliberately becoming mandatory on host grants and waiters (schema, Rust and TypeScript, another agent's change). Production call sites fixed: gate waiter (`holderStartV1`), foreign-grant stand-in (0 when the row has none), remote-execution load grant and waiter, offload admission waiter (own process start), ready-stage claim grant (0, the claim records no start). About 99 test fixtures in `host-capacity/🧪️tests` still lack it; their owner is migrating them (files edited minutes ago), so I did not overwrite them.
- Cargo `replay`: `Array.isArray` narrowing made the `row` callback parameters `any`; they are annotated with `CargoPreparationInputV1`.
- `ImportMeta.vitest` is not an error: it appears only under the root tsconfig. The owning package tsconfig (`vitest/importMeta`) checks that file clean.
- Remaining `tsc` noise under the root config is not from this ticket: missing `.d.mts` for `.mjs` imports (the repo typecheck handles them), in-flight APIs (`workerStatus`, `tokenWaitMilliseconds`, `onInference`, `unitKeys`), and the `followup` tests that expect `fallbackCeilingMegabytes` 8192 against the new `nestedPlanFloorMegabytes` policy value (8600).

## Fourth round: the nested plan floor
- How 8600 arose: `estimates.nestedPlanFloorMegabytes` (2048) was passed as the `floorMegabytes` of `scaleHostRequestV1` for `run`, `run-many` and `affected`. That function raises the fixed block by whatever the minimum-jobs need lacks to reach the floor (here 408 MB, from 1640 to 2048), on top of a preferred total that the class ceiling had already capped at 8192. The preferred request, and so the follow-up grant, became 8192 + 408 = 8600, beyond the generic fallback ceiling.
- Fix (the floor must raise only the run's own minimum, never the ceiling): `scaleHostRequestV1` has a separate `planFloorMegabytes` argument. A request that may take more jobs reaches it by moving megabytes from its per-job share into its fixed block, so the preferred total is unchanged; only a request without such room raises the fixed block as before. The learned phase floor (`floorMegabytes`) keeps its old behaviour, so the Python oracle vectors stay valid (the estimates, phases and followup suites of the process module pass again). `🌡️host-capacity/🟦️.ts` passes the plan floor separately for the request and the growth request.
- Results: process module host-capacity tests 30/30 (estimates 16, phases 14, followup 11); build host-capacity 27/27; the two 8600 followup tests pass.
- The last followup test ("... asks for the full grant at the door") was bisected in scratch copies outside the live tree (policy overrides through a preload, the HEAD decision file, a copy of the test with logging):
  - Neutralising `farHead*`, the `maintenance` row and the plan floor changed nothing, and the immediate-not-prerequisite rule and the live-parent growth rule are not on this path (the test is not immediate and has no growth).
  - The decision itself is not the cause: the HEAD version of `evaluateHostCapacityV1` gives the same verdict as the live one. A full request of 5632 MB (1 fixed + 2 jobs) fits beside the 13500 MB held machine with 6980 MB of headroom.
  - Cause: the test's held machine is a fresh, unobserved grant, which the committed policy `memory.rampLookaheadMilliseconds` (30 s of a 60 s ramp, added in commit c7d39e7) counts only for the share it will reach within the lookahead, about half. The test was written before that policy and never updated. With the grant retained and not ramping (`retainReservation:true`, `rampMilliseconds:1`) the machine counts in full (headroom 2404 MB) and the full request waits, as the test states.
  - The new behaviour is intended, so the expectation changed, not the decision: `holdMachine` in `🌤️followup/🟦️.ts` now holds its memory as a retained, already ramped reservation.
- Result: followup 19/19, build host-capacity 27/27, process host-capacity 30/30 (followup 11/11).
