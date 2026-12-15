# Typecheck tool fixes

Base: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/` (called `B/` below).

## 1. A failed refresh of stale generated inputs no longer drops the diagnostics
- `B/🏃️local/🦀️.rs` `execute()`: a failing `produce-stale` call is no longer fatal.
  - Cancellation still refuses with `cancelled`.
  - With policy `requireFreshInputs: true` it still refuses with `generate.failed`.
  - Otherwise it sends the bilingual notice `progress.stale-failed` (targets and reason) and continues to `compile`.
  - The result gets `staleGenerated: [targets]`. Status stays `passed` or `failed` by the compile outcome, so the exit code is non-zero only when compile fails or the policy requires fresh inputs.
- TS twin `B/🟦️.ts` `runTypecheckV1`: the same behaviour. Only the targets that did not settle are reported as stale.
- `renderTypecheckResultV1` prints `totals.stale` ("NOT CLEAN" / "NICHT SAUBER") instead of "passed" whenever `staleGenerated` is non-empty.
- Schema-first: `Result.staleGenerated` (optional) and policy `requireFreshInputs` (required, default false) in `B/🧬️schema/🔣️.json`; value in `B/🔣️.json`. Texts in `B/📖️texts/🔣️.json`.
- Tests:
  - `B/🧪️tests/🟦️.ts`: the strict-gate tests (`requireFreshInputs:true`) still refuse. New assertions cover the continue-and-mark-stale path in de and en, the "NOT CLEAN" rendering, and the CLI exit code 0 with `staleGenerated` in the JSON.
  - Rust: `local::a_failed_refresh_of_stale_inputs_is_announced_in_both_languages_and_policy_chooses_the_gate` passes (`test_rust`, no_merge).

## 2. `repo run-many` of the generate targets hangs
Evidence: `.cache/f/runs/20261214T060624745Z-10833-a620hq/output.log` (and the two sibling runs).
- It is not a verify loop. "Verifying build tools" climbs 128 to 11648 entries, then "Preparing build tools" and "Verifying build tool integrity" run. Repeated lines are one run per nested launch.
- The last progress event of the stuck child is `native:existing-journal:read:233:0`, published by `observeExistingNativeStorageStateV1`. This is the funding snapshot before the Nx graph pool pass (`nxGraphCacheStoreV1` `nativeFundingSnapshotV1`, then `pool()`, which takes the exclusive queued lease `nx:graph-pool:<hash>` with no timeout).
- After that the child printed nothing for 40 min and used no CPU (only the 40 s "still running" heartbeats and the parent's "typecheck:local remains active" echo). The in-process watchdog killed it with 124.
- The parent reported "last phase started: source.served" throughout.
- Not pinned statically: which lease or condition the child waited on. The candidates are the exclusive `nx:graph-pool` lease and the shared native-storage cohort lease, both held by the parent or other agents. `leases_status` showed no cycle after the fact. A live repro was not run because the host is memory-starved.
- Fix applied at the caller, which is where the silent wait cost 40 min: `B/⌨️command/🟦️.ts` `produceTypecheckInputsV1`.
  - A progress stall watchdog treats the child's own heartbeats (`still running after`, `still working after`, `remains active on`, the parent's `"owner":"typecheck"` echo) as no progress.
  - After `producerStallMs` (policy, 600000) without a real line it stops the child (SIGTERM, then SIGKILL).
  - It refuses with `typecheck.producer-stalled` (en/de), naming the owners, the seconds, the last progress line and the run folder. For the observed case that would be `native:existing-journal:read:233:0`.
  - Batches that did not stall still settle.
  - Together with fix 1, typecheck now continues to compile with a stale notice instead of aborting after 40 min.
- Test: `a producer child that only prints heartbeats is stopped and refused with the last progress it showed` passes. It was run directly with the bun binary, filtered by name.

## Verification notes
- `test_file` on `B/🧪️tests/🟦️.ts` ran a stale copy of the file (44 tests, my new test absent). The run's only failure was the DECLARATION DRIFT LAW test, caused by other agents' `.d.mts` edits (`ownerRecordDirectory`, `backgroundGrantWorkersV1`); it is unrelated.
- Direct bun run of the full file: 43 pass; failures were the same drift test plus my test before its key was corrected (`build.typecheck.producer-stalled`). The new test passes after the correction.

## Needs a native rebuild to take effect
- Fix 1 on the native path: `🏃️local/🦀️.rs` is part of the repo launcher binary. The TS side takes effect on the next sealed promotion.
- Rust policy and text additions are embedded (`include_str!`), so they also need the launcher rebuild.
- Not rebuilt or handed over (host constraint).
