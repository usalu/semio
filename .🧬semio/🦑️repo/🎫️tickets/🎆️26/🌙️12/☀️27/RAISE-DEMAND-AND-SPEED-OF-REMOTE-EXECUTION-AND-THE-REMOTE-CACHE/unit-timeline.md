# Unit timeline: where the "away" time of an offloaded unit goes

Stage `~/.local/share/semio/unit-timeline-stage` (after `common-batch-7-stage`, `5a8-1-stage`). Not landed.

## The `offload-run` row gets two objects

`steps` (schema `UnitSteps`): Unix milliseconds, grouped by the clock that stamped them.

| Clock | Steps |
| --- | --- |
| requester | submitted, received |
| scheduler | accepted, queued (first time), leased (final assignment), reported |
| worker | pickedUp, started, finished |

`awayMilliseconds` (schema `AwayMilliseconds`): only durations, each from one clock.

| Field | Meaning |
| --- | --- |
| total | (received - submitted) - (finished - started) |
| preparation | queued - accepted: cache check and input lease |
| queued | leased - queued: includes the time of refused attempts |
| admission | started - pickedUp: host admission and reservation on the worker |
| outsideScheduler | (received - submitted) - (reported - accepted): request and answer in transit, client reconnects |
| remainder | total minus the four above: task delivery and report delivery |
| attempts, refusals | number of assignments; reason and held time of each refusal or retry (first 8) |

total = preparation + queued + admission + outsideScheduler + remainder.

## How it travels

- Scheduler to requester: `ExecuteOperationMetadata.partial_execution_metadata.auxiliary_metadata` of the finished operation (`type.semio.dev/scheduler-timeline`, schema `SchedulerTimeline`). The action result, its stored bytes and all keys are unchanged.
- Worker to scheduler: header `x-semio-picked-up-milliseconds` on the task report. The report body is unchanged, so an old scheduler accepts a new worker.
- `started` and `finished` are the standard `worker_start_timestamp` and `worker_completed_timestamp`.

## When an object is missing

- Old scheduler or old requester, cached result, operation restored or adopted after a scheduler restart: no `steps`, no `awayMilliseconds`.
- Old worker: no `pickedUp` and no `admission`; that time is in `remainder`.
- Requester that joined an operation already running: `steps` only.
- Command offloads and checkout tests get nothing; only compile units.

No change of placement, admission, timeouts or retries.

## Test status (2026-12-27)

Ran with `repo stage test` on `~/.local/share/semio/unit-timeline-test-stage` (live + 5a8-1 + common-batch-7 + this stage). common-batch-7 is now `b7-source-stage`; the two files of this stage that came from it are the same there, so the results stay valid.

| Test file below `🌐️remote-execution/` | Result | Exit | Time (with overlay sync) |
| --- | --- | --- | --- |
| `🗓️scheduler/🧪️tests/⏲️unit-timeline/🟦️.ts` (new) | 3 pass, 1 fail | 1 | 1555 s (first overlay build) |
| `🗓️scheduler/🧪️tests/🟦️.ts` | 42 pass | 0 | 238 s |
| `🗓️scheduler/🧪️tests/journal-handover.test.ts` | 1 pass | 0 | 162 s |
| `🗓️scheduler/🧪️tests/📌️pinned-operations/🟦️.ts` | 1 pass | 0 | 196 s |

- The red one: a fault of the test, not of the code. Its clock started at 1,000,000 ms, so the worker clock five hours behind gave stamps before 1970, which the schema refuses. Both the test and the Python model now start at 1,000,000,000 ms. **The fixed test has not run yet**; it runs in the combined check (`rce-check-stage`), as do all other test files.
- One earlier run ended with exit 137 (killed), before any test.
- Typecheck not run.

## Still missing: proof "red without the change"

Put these seven files of a stage that holds the new test back to the version without this change, then run `🗓️scheduler/🧪️tests/⏲️unit-timeline/🟦️.ts` once. Expected: red.

| File | Take it from |
| --- | --- |
| `🏗️build/🌐️remote-execution/🟦️.ts` | `b7-source-stage/tree` |
| `🏗️build/🏃️execution/🧬️schema/🌐️remote-execution.json` | `b7-source-stage/tree` |
| `🏗️build/🌐️remote-execution/🗓️scheduler/🟦️.ts` | `5a8-1-stage/tree` |
| `🏗️build/🌐️remote-execution/🚀️offload/🟦️.ts` | `5a8-1-stage/tree` |
| `🏗️build/🌐️remote-execution/🖥️server/🟦️.ts` | live tree |
| `🏗️build/🌐️remote-execution/👷️worker/🟦️.ts` | live tree |
| `🏗️build/🌐️remote-execution/🚀️offload/🔌️client/🟦️.ts` | live tree |

Paths are below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`.
