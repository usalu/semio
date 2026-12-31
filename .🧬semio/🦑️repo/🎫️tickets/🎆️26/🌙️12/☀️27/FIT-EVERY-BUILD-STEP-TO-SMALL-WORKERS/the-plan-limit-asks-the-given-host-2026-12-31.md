# The plan limit asks the given host (31 December 2026)

Stage `the-plan-limit-asks-the-given-host-stage`. **It waits for `closures-are-derived-beside-the-take-stage`**: it lies on that stage's text of `📦️project-nodes/🟨️.mjs` and lands only after it. Not landed.

## Fault

`graphOwnerEnforcementV1` is given the size of the host, but called `planStageLimitBytesV1(environment)` without it (live lines 664 and 666), so the machine the read runs on decided the cap of a project that runs alone. `planStageLimitBytesV1(environment, hostMegabytes, policy)` takes the host second, in megabytes, which is the unit of the value `host` that the function already holds.

## Other callers

| Caller | Has a host? |
|---|---|
| `🪜️plan-stage/🟨️.mjs` lines 97 and 125 | yes, and hand it on |
| `🪜️plan-stage/🟨️.mjs` `createPlanStageGuardV1` default | no |
| `🧽️settle/🟨️.mjs` lines 35 and 66 | no |
| `📦️project-nodes/🟨️.mjs` `deferOffer` and `warmWaveV1` | no |

Only the two places with the fault are mended.

## Real runs

The one real call of `graphOwnerEnforcementV1` (the inference of a read) passes no host, so it asks the machine it runs on, as before. Nothing changes outside the tests.

## Tests

- Red proof: `🧪️tests/🛑️too-heavy`, last-but-one case of the solo limit, unchanged (4638375936 expected, 4723834880 before).
- New: `🧪️tests/🖥️given-host` (cases in JSON under a schema, oracle `🐍️.py`, which passes).
- A given host of 32 GB never reaches the two mended lines: from 18.8 GB (`serveHeadroomMegabytes` 9400, half the host admitted) a host enforces nothing and the function returns before them. The 32 GB case therefore passes before and after; the two 16 GB cases are the ones that go from red to green.
- Runs: `the-plan-limit-red-CHECK-ONLY-stage` and `the-plan-limit-green-CHECK-ONLY-stage` (closures-are-derived without and with the mend). Results: not yet in.

## The first case of `🛑️too-heavy`

Stays red for its own reason and is not touched. What it wants does not hold as written: the read loop (live line 835) catches **any** `owner-too-heavy` error, not only the one of its own scope (`ownerStopBelongsToScopeV1` exists in `🎯️owner-scope` and is not used there). A foreign owner's stop that arrives while this scope is not exceeded would end the job with no result and no entry in `tooHeavy`. Read, not reproduced; whether such a foreign stop can arrive past `retryForeignOwnerStopV1` is open.

## Landing

- Sum: `33691e1420939976d3d117f3fef4dd48f439d970991e76d6ac5e8fe702638ce7` (5 files).
- Landing steps: one (1 program file).
- Stage reach: clean; contract 0, rust 0, native 0, worktree 0; one file in the sync digest (no stop); graph version not moved.

## Order changed (word of the main session, 31 December)

The foreign-owner-stop mend lands first, as `a-foreign-owner-stop-first-stage` (561182d6…, laid by the coordinator on live's text). This stage is rebased onto it, only in `📦️project-nodes/🟨️.mjs`, after the coordinator says it is live, not before; then the sum on this page changes.
