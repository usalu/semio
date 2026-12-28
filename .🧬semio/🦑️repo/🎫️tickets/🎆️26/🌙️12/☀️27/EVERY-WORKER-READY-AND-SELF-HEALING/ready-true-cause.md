# Readiness: true cause, host-starved, bounded hold, degraded re-report

Stage `~/.local/share/semio/ready-true-cause-stage` (`after`: `b7-2-source-stage`). Not landed. Live tree unchanged.

## Why the deadline did not end m15's 23170 s run

The 3600 s is only the soft deadline. After it, `readyDeadlineV1` answers `extended` while the run showed progress or a live capacity wait (`sinceProgressMs: waitingLive ? 0 : …`), up to 8 × 3600 s for `workspace` (`stageHardCapMultipliers`, progress ceiling 24 ×). Waiting therefore counts as progress. The warden ended the run first.

## What changed (paths below `…/🛰️sidecar/🚦️ready`)

| File | Change |
|---|---|
| `🥵️host-starved/` (new: `🟦️.ts`, `🐍️.py`, `🧪️vectors.json`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.test.ts`) | Class, preemption count, bounds, retry wait, kept failure, starvation counter. |
| `🟦️.ts` | New code `host-starved` before the stall and failure branches; watcher counts preemptions and ends the run (stop reason `starved`); counter in the local state and `ready.json`; degraded report only for a stage that is not held and a failure newer than the last reported one. |
| `🧬️schema/🔣️.json` | `StageStop` `starved`; code in refusal enum, `refreshKeepingFailureCodes`, `resourceBackoffCodes`; texts en/de; `Status.starvation`. |
| `🔬️stage-cause/🧬️schema`, `🧪️vectors.json` | German snapshot notice and SIGTERM lines are wrappers; project-graph and resident-service errors rendered without machine root, reference and count; preemption is a waiting line with a stable key; stop reason `starved`; 6 real-log vectors. |
| `🌲️process-tree/🧹️containment/` (`🟦️.ts`, schema) | Kill reason `starved`, en/de. |
| `📣️blocker-report/` (`🟦️.ts`, `🐍️.py`, `🧪️vectors.json`, test) | `readyDegradedReportV1`, marker kept in the local state (`reported`). |

## Policy numbers (`🥵️host-starved/🧬️schema`)

Preemption maximum 3 (the command allows itself 5 reruns); total bound for a preempted or waiting run 2 h (twice the stage timeout); retry 5 min doubling to 1 h.

## Behaviour to watch

- A starved run: no attempt, no blocker, not degraded by it; a worker already degraded on the same inputs stays so.
- A run with any real error line is never starved (a broken project graph still degrades).
- A preempted `workspace` run older than 2 h is ended even while it compiles; finished units stay cached.
- A warden cancel stays `memory-cancelled`, a plan "measured above the broker" stays with plan funding.
- The blocker reporter still submits each fault once per role start: a new run with the same fault inside one start adds no second confirmation.

## Also in the stage

- Starved runs are counted apart from `attempts` in the local state (`starvation`: stage, count, first, last) and published in `ready.json` with an English and German sentence, until a run of that stage really ends.

## Tests (run 3, composition 5a8-1 + b7-source + this stage; stage test exit 1)

| File (below `🚦️ready`) | pass/fail |
|---|---|
| `🥵️host-starved/🧪️tests/🟦️.test.ts` | 5/2 |
| `🔬️stage-cause/🧪️tests/🟦️.test.ts` | 9/0 |
| `🧪️tests/🔬️stage-cause/🟦️.ts` | 9/0 |
| `📣️blocker-report/🧪️tests/🟦️.test.ts` | 16/0 |
| `🌲️process-tree/🧹️containment/🧪️tests/🟦️.ts` | 17/0 |
| `🩹️degraded/🧪️tests/🟦️.test.ts` | 2/0 |
| `🩹️degraded/🧪️tests/loop.test.ts` | 11/0 |
| `🩹️degraded/🧪️tests/🔬️probe.test.ts` | 3/1 |
| `🧪️tests/✋️held-stages/🟦️.ts` | 13/0 |
| `🧪️tests/⏱️timing-cause/🟦️.ts` | 2/0 |
| `🧪️tests/🔄️refresh/🟦️.ts` | 18/1 |
| `🧪️tests/🟦️.ts` | 75/1 |

Only the overall exit code (1) is printed, none per file. Run 1: exit 1, load error from an incomplete composition. A run at 07:07 was stopped (exit 130) during the overlay refresh.

### The two host-starved failures (wrong assertions, corrected, not rerun)

1. Old `toMatchObject({code:"stage-failed",starved:expect.any(Number)})`; new `toMatchObject({code:"stage-failed",tail:failure.tail})` plus `starvation.count >= 1`. The count lives in the state, not in the failure record.
2. Old `expect(existsSync(exitFile)).toBe(true)`; new `expect(await ended).toBe(143)`. The runner removes the exit receipt after reading it (`rmSync(inflight.exitFile)`); what counts is that the process ended on the stop signal. The result assertions above it passed.

One further change after run 3 is untested: the counter reset now rewrites the persisted state instead of the in-memory one, so it cannot store the per-stage attempt count of `image-need-stage` over another stage's failure.

### Other failures

- Refresh: stale test, corrected in `ready-tests-repair-stage`.
- Main file: the failing case is a load-timing stall test of the `tools` stage (load about 70).
- Degraded probe: the test's temporary directory is below the checkout (the test preload puts it below `<checkout>/.cache`, see `scratchHomeV1`), and `Bun.resolveSync` walks up to the parents' `node_modules`, so `--no-install` exits 0. Checked here: exit 1 from the system temp directory, exit 0 from a folder below a checkout with packages. The test is wrong, and the code is weak too: a checkout without packages counts as proven when any parent folder has them. Suggested fix (not made): probe `<root>/node_modules/<name>/package.json` without walking up.

## Merge with image-need-stage

Three-way merge of `🟦️.ts` is clean (no conflict). By reading, both counts agree: `image-need` scopes `attempts` to the running stage before the starved branch, so a starved run writes that stage's own count (0 after another stage's failure) and raises none. Like any new failure, it replaces another stage's failure record. No test covers the two together.

## Adopted other stage that fails (added later)

- Cause: the branch for an adopted other stage wrote one timing row and `continue`d. Now only a clean end does; a failed or interrupted end switches `row` to the ended stage and runs through the same recording code as an own stage (no second copy, no new function).
- Which failure stays (`🥇️kept-failure`): a failure of another stage that still applies stays when it outranks the new one: a degrading code before a non-degrading one (starved, interrupted, deferred), else the earlier stage of the chain. Its attempts are kept; the ended stage's mirrors, closing line, timing row and blocker are still written, its count is not stored.
- The turn after: the record carries the plan digest, so `readyStageRetryV1` backs off whichever stage is next; no other stage runs and clears it. The fake runner of `failure-log` needs no change. Consequence: a starved adopted `workspace` also holds an earlier stale stage for its wait (5 min to 1 h).
- `failure-log` test: the original of `ready-tests-repair-stage` (a2018e05), unchanged.

## Prepared run (not started)

`ready-true-cause-run-all.sh`: 17 files over live + `check-b7-2-rebased-stage`, `image-need-stage`, this stage, `ready-tests-repair-stage`, composed by `ready-true-cause-compose.py <target> <layers...>` into `~/.local/share/semio/ready-true-cause-test-stage`. The stage is rebased on the first two (`after` in `stage.json`).

Not verified: no test ran since run 3; no typecheck; red on the lower stage is argued, not shown.
