# Capacity Head-of-Line Blocking and Over-Reservation, 2026-12-08

## Findings (root causes, from `repo capacity status --json` at 11:13 and the pending code)

1. The live gate runs the **sealed snapshot 3ad4eeb49f87** (promoted 11:36, "not promoted (tests-failed)" afterwards). The 17 pending host-capacity changes are not live. They already contain bounded (EASY) backfill: `hostBackfillShadowV1`, `hostBackfillVerdictV1`, `wait.backfillMarginBasisPoints`, and learned `expectedMilliseconds` carried from the class estimate into request and grant (`rampHostRequestV1`).
2. The live ledger rows (graph-plan, cargo, quiet run-many) and every live waiter carry **no `expectedMilliseconds`**. Without an estimate a head has no shadow, so the strict reservation holds: a near head (3088 of 3584 MB free is 86 percent, above `farHeadBasisPoints` 75 percent) keeps the next free room until `starvedMilliseconds` (30 min). That is the 20 minute wait of the 1688 MB and 768 MB waiters. Even with estimates only requests that end before the head's shadow (head not aged) or fit beside it at the shadow (aged head) run ahead; at that snapshot 509 MB would fit beside the head, so the 1688 MB request correctly keeps waiting. The three running grants hold 3885 MB of the 7304 MB reachable, and the 3584 MB head only fits once something ends.
3. The pending policy gives `run`, `run-many` and `affected` a `slotMegabytes` of 4096 (3 slots on 16 GB). Two decision suites used operation `run` with five running grants, so every waiter answered `run-slots`: `🪂️easy-backfill` (3 failing tests) and `🪑️head-yield` (2 failing). These suites were red in the pending tree and are part of why promotion failed (tests-failed).
4. Over-reservation: the cargo grant carries a learned ramp of 1106 s and `curveMegabytes` 4027. While ramping (and inside `settledAfterMilliseconds`) an idle or settled grant was charged at least `rampIdleKeepMegabytes` (3072 MB), however little it held (512 to 783 MB). The graph plan is already elastic (charged about 3136 MB for 2880 MB held), so its 4259 MB reservation is not what the ledger charges.

## Changes

- `📏️decision/🟦️.ts`: new `hostKeepFloorMegabytesV1`; `keptBeforeIdleV1` (idle and settled branches) uses it. For a class with a measured curve the floor is what the grant holds plus the larger of `elastic.marginMinimumMegabytes` and `elastic.curveKeepBasisPoints` of what the curve still adds, never above the old constant, so a cargo job holding 512 MB of 4027 MB is charged 1391 MB instead of 3072 MB. Never under what it holds; it grows back at the next heartbeat (ledger books the larger of charge and resident), and a grant above a quarter of its reservation is charged whole again.
- `📏️decision/💳️charge/🦀️.rs`: the same rule (`keep_floor`) for the native evaluator.
- Fixture fixes: `🪂️easy-backfill/🟦️.ts` and `🪑️head-yield/🟦️.ts` use the unslotted operation `command` (the slot rule has its own suite `🎰️run-slots`).
- `🪂️easy-backfill`: per-case `availableMegabytes` in the fixture, oracle and test; three live vectors of 2026-12-08 (head 3584 MB at 3088 MB spare: young head runs the 768 MB request ahead by time and refuses 1688 MB; aged head admits only what fits beside it; no estimates keeps the strict reservation); the "never delays the head" test now derives the real shadow (first release that makes the head fit) instead of the first end.

## Tests (language-agnostic, oracle first)

- New: `📏️decision/💳️charge/🧪️tests/curve-keep.json` (inputs and oracle expectations), `curve-keep.py` (independent Python oracle, standard library), TS test in `🟦️.test.ts` (TypeScript equals oracle equals vectors; headroom released while idle and taken back on growth), Rust test `ramping_grant_is_charged_by_the_measured_curve` in `🦀️.rs` over the same JSON.
- Honest order note: the curve-keep code change was written before its vectors; the vectors fail against the old constant (1391 versus 3072) by construction.

## Results

- `repo test-file` on `🪂️easy-backfill`, `🪑️head-yield`, `💳️charge/🧪️tests/🟦️.test.ts`: all passed (easy-backfill 5 pass, 1 skipped native; head-yield 4 pass; charge 4 pass). Before the fixture fix: easy-backfill 3 fail, head-yield 2 fail. `🪂️backfill` and `🎚️elastic-reservation` passed before and are untouched.
- Rust: `repo cargo ... -- test -p semio-framework-capacity-decision` could not start: "capacity policy of the checkout is unreadable or no longer fits this repo binary (x-contract) ... reinstall repo". The Rust change and its test are therefore **not compiled or run**. The native evaluator test in easy-backfill is skipped without `SEMIO_NATIVE_CAPACITY_EVALUATOR`.
- Full host-capacity TypeScript sweep (143 files, run before the warden edits): 135 passed, 8 failed. 7 failures are `.feature` files (`followup`, `upgrade`, `stale-sample`, `handover`, `quiet`, `liveness`, `blockers`): the `testing/contract` rule refuses scenarios without `@id`, `@level`, `@mode` tags and the typescript adapter lacks `defineTestAdapter` (unrelated to this change, not touched). The 8th, `foreign-accounting`, failed for the run-slots reason (operation `run`); fixed to `command`, not re-run (see below).

## Warden victim selection (coordinator request after the raster cargo kill)

Request: (a) count unmanaged memory and swap growth in admission, (b) prefer the newest or cheapest job as victim, suspend instead of terminating when swap does not grow fast, (c) report a killed cargo job as cancelled by the memory guard, with victim-selection tests.

- (a) Admission already subtracts unmanaged resident memory (`unmanagedMegabytes`, the greater of the measured foreign footprint and the interactive reserve; 5804 MB in the live status) and stops on swap activity (`hostSwapStopV1`). Swap growth per minute is measured by the warden only and is not a field of the admission host sample; adding it needs a sample and schema change. **Not done.**
- (b) Done in `🛡️warden/🟦️.ts` (`decideHostWardenV1`, danger loop) and mirrored in the oracle `🧪️tests/🐍️.py`: within the leading victim class (same last-resort flag, tier, build-criticality; never for subjects above their grant) a victim whose end alone covers what is still missing is chosen by cheapest redo (`order`: least wall time per megabyte, so the newest unit goes before a 50 minute compile); when none covers it the largest goes first as before, then the next pick is again the cheapest covering unit. Suspending instead of cancelling at danger was **not** done: eight existing laws (`danger by available memory never suspends`, `no pause first`) hold that a stop frees no memory at danger; I tried it and reverted it. Only a granted subject within its grant (tier 2) is suspended, unchanged.
- (c) The cancel record and the Cargo retry path already report a Warden cancellation for native-build Cargo (`🧯️warden-retry`, `HostWardenCancelledErrorV1`). Whether the generic `repo cargo` ingress that ran the raster test prints "cancelled by memory guard" instead of exit 137 was not verified or changed. **Not done.**
- Tests: two cases in `🛡️warden/🧪️tests/🧫️fixtures/🔣️.json` (a 900 MB young unit covers the 838 MB deficit and is cancelled, the 1400 MB 50 minute compile is spared; when no unit covers the deficit the largest goes first, then the cheapest covering one), a test in `🦺️victims-and-backpressure/🟦️.test.ts`; eight existing cases changed their expected victim (largest covering became cheapest covering; names edited accordingly). The independent oracle `python3 🐍️.py --check` is consistent with the fixture. **The TypeScript warden suites were not run against the change**: `repo test-file` now fails to start (`Closed compiler builtin-read import coverage refused` in `🔬️test-file/🧪️vitest/🟦️.ts`, a file I did not touch; another agent's edit in flight). Treat the warden change and the `foreign-accounting` fix as unverified in TypeScript.

## Promotion

Promotion is needed for any of this to reach the live gate: the live defects come from the sealed snapshot lacking the pending estimate and backfill code. Not installed, not promoted. The repo binary also needs `repo run repo-mcp:install` before the native (Rust) path can be built against the changed schema contract.

## Limits

- Backfill stays sound only with estimates: no estimate on the running grants means the strict reservation, by design. Not changed: the near-head 30 minute bound and past-due estimates (counted as never ending).
- The shrink of a cargo grant relies on the warden and the next heartbeat for a burst; there is no separate pressure guard beyond the existing warden.

## Changed files (host-capacity)

- `📏️decision/🟦️.ts`
- `📏️decision/💳️charge/🦀️.rs`
- `📏️decision/💳️charge/🧪️tests/🟦️.test.ts`
- `📏️decision/💳️charge/🧪️tests/🦀️.rs`
- `📏️decision/💳️charge/🧪️tests/curve-keep.json` (new)
- `📏️decision/💳️charge/🧪️tests/curve-keep.py` (new)
- `🧪️tests/🪂️easy-backfill/🟦️.ts`, `🐍️.py`, `🧫️fixtures/🔣️.json`
- `🧪️tests/🪑️head-yield/🟦️.ts`
- `🛡️warden/🟦️.ts`, `🛡️warden/🧪️tests/🐍️.py`, `🛡️warden/🧪️tests/🧫️fixtures/🔣️.json`, `🛡️warden/🧪️tests/🦺️victims-and-backpressure/🟦️.test.ts`
- `🧪️tests/🪑️foreign-accounting/🟦️.ts` (operation `command`)
- this report
