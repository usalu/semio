# 🔭️ "Fleet observation exceeded 8000 ms waiting for replica divergence report" (agent hubload, 2026-12-26 evening)

## What it reads

`fleetManifestDivergedOriginsV1` on `/Users/Shared/semio-store` (local disk of the hub): for 23 origins `v1/origins/<origin>/attest.json` and `retired.json` (18 present, 3 KiB); only when heads differ or an origin holds stale puts also the heads and journal windows. No lock, no wait for a writer. Asked before every placement (`peers`), memoised 20 s per process.

## Measured on the hub (18:38, load 76)

| Run | Time |
| --- | --- |
| divergence read alone, 3 times | 61, 60, 30 ms (34 to 42 ms CPU) |
| whole observation `peers()` in a quiet process | 11 to 47 ms |
| the same with the stage | 11 to 233 ms |

## Causes

1. **Shown: the divergence check had no budget.** The code reads `CHECKOUT_TEST_POLICY_V1.wait.divergenceMilliseconds`, which the schema never declared. The limit was `NaN`, which `setTimeout` takes as 1 ms (`TimeoutNaNWarning` in `land-5a3.log` and in my probe). Every report that was not read within about 1 ms named nobody: diverged workers were not excluded.
2. **Shown in code: the message blames the wrong source.** A phase that finishes after its wall-clock deadline is discarded; with nothing pending the error names the last source started, which is `divergence`.
3. **Inferred: the 8 s were the gate process's own synchronous work** (the four gates share one process). The reads take milliseconds in a quiet process; I did not profile the land process.

## Stage `~/.local/share/semio/fleet-observation-stage` (8 files, live = base, independent of 5a3, not landed)

- `⏱️phase`: optional `responsive` budget. Each look at the clock credits at most one step (50 ms), so the process's own blocking does not count; a wall cap of 4 times the budget still ends the phase. A `NaN` budget throws.
- `🧭️replica`: the observation and the divergence read use it. Divergence budget 5000 ms, declared in the replica schema (`divergence`, `responsive`). A read that fails or stalls keeps the last complete judgement for 120 s; without one the observation fails (no worker is trusted). Before, it named nobody.
- Tests: `⏱️phase/🧪️tests` (fixture, Python model, a blocked-loop case) and two changed and one new case in `observation-deadline`.

**Behaviour change to know:** diverged workers are now really excluded (none was judged diverged at 18:38 and at 19:00).

## Tests

| Test | Result |
| --- | --- |
| `repo stage test`: phase 3, serving 1, zero-wait 1, replica suite 13 (1 skip) | pass |
| `observation-deadline` | failed once in `stage test` (harness); fixed test files then ran with `bun test` in the stage overlay: 5 pass |
| `repo stage typecheck` (21 files with importers) | passed |
| `repo land check` | not run |

## Overlap

None of the 8 files is in `cache-wedge`, `hubload`, `dispatch`, `upload`, `common-batch-6a`, `serve-last-good`, `remote-charge` or `common-batch-5a3`.

## "Refused 2 times in a row, stops asking"

The rule counts `infrastructure`, which the client returns for any thrown error, a slow local read included. I did not change the client or the circuit: both are in `6a` and `serve-last-good`. With the responsive budget a slow process no longer produces that error; what still does is a store read stuck for 8 s of responsive time.

**Still open:** the first refusal in the same log was `the upload of the request took too long`. It is the upload phase of `🔌️client/🟦️.ts` with a wall-clock budget, the same weakness. After `6a` and `serve-last-good`: pass `responsive` there too, and give a local observation failure its own reason that the circuit does not count.
