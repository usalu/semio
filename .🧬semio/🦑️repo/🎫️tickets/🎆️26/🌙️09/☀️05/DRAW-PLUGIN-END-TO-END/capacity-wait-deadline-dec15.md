# Capacity Wait Deadline: A Request Waits Only While Admission Is Reachable

Dec 15, 2026. Ticket folder: `DRAW-PLUGIN-END-TO-END`.

## What happened

On Dec 15 a `repo capacity run --memory=...` request waited from 06:18 to 14:16 (8 h) and was then refused with "even if every run of ours ended this machine could give out only 1368 MB ... did not change for 15 s, so waiting longer cannot help".

## Cause

Only one bound existed, the **unreachable rule** (`wait.unreachableMilliseconds`, 15 s): a request is refused once its least need exceeds what the host could give out *even if every run of ours ended*.

- The ceiling it checks (`reachableMegabytes`, the "drain") counts the memory of **every** grant of ours as freeing up, including a dev server (`interactive-service`) that holds 1500 MB for hours and does not end on its own.
- Every time other applications gave memory back for a few seconds, the ceiling rose above the request's least need and the 15 s timer **restarted**.
- A request that is not admitted, because the services keep what they hold and the short runs keep churning in and out, therefore never reached 15 s of unbroken unreachability until the last cycle happened to end in the low.
- `wait.deadlineBatchMilliseconds` and `deadlineInteractiveMilliseconds` are not a wait deadline: they only add a "past the wait limit" suffix to the progress line and allow a soft stop to admit a reduced start.

## Fix

A second ceiling and a second clock, next to the old rule.

| Piece | Where | What |
|---|---|---|
| `wait.longLivedOperations` | schema, shipped policy | Operations whose grants live until someone stops them: `interactive-service`, `serve`, `daemon`. |
| `soon` | `hold()` in `service_held` (Rust), `hostServiceHoldV1` (TS) | The most the host could give one request with every **other** grant ended and the long-lived ones still running: `min(available + observed of short runs - floor, budget - booked by services)`. |
| blocked | `blocked()` / `hostServiceBlockedV1` | A service runs and the least need exceeds `soon`. Lent and nested grants are not counted. |
| `wait.serviceHeldMilliseconds` | schema, shipped policy (1 800 000 = 30 min) | The overall deadline: the time spent blocked by services, **summed over the whole wait**, a step counting at most `heartbeatMilliseconds` (a suspended machine does not count). Memory that comes back for a moment stops the count but never restarts it. Absent: no limit. |
| `Bound` | `selection/bound.rs` | One place that owns both clocks (old unreachable timer, new service clock) and judges each wait. |
| progress | `waitingServices` (en, de) | Appended to the full and the periodic "again" line: the held size, the holders with sizes (`dev server (running, 1 job(s), 1500 MB)`), what the request needs, what can free up without them and the seconds left. |
| refusal | `memoryHeldByServices` (en, de) | Names the services and their sizes, the request's least need, the ceiling without them and the time spent, and says what to do: stop the services or lower `--memory` to at most the ceiling. |

Unchanged: the 15 s unreachable refusal (it runs first and fires long before the service limit), the light lane, head-of-line and starvation rules, the evaluation shape (`reachableMegabytes` is untouched, so no decision fixture changed), graph plans, `cargo-growth`, quiet and elastic requests (the same exemptions as the old rule).

The TS gate (`🎫️gate/🟦️.ts`) has the same rule, built from the same pure functions in `⛓️hold-and-wait/🟦️.ts`, so both implementations refuse alike.

## The 8 h scenario as a corpus case (simulated time)

`🧪️tests/⏲️service-held/🧫️fixtures/🔣️.json`, scenario `incident`: 16 GB machine (floor 3276 MB), dev server holding 1500 MB, request needing 2112 MB. Every 600 s other applications leave 3108 MB for 590 s (the request fits "even if every run of ours ended", but not beside the service) and take it again for 10 s (1368 MB, the number of the incident); at 28 790 s they stay low.

| Rule | Outcome (oracle) |
|---|---|
| Old rule only | refused at 28 805 s (8 h 0 min 5 s): the 10 s lows never reach 15 s |
| With the service limit | refused at 1 800 s |

Other scenarios: `services-stop` (admitted when the dev server ends, never refused), `short-runs-churn` (waits for short commands, admitted when they end, never refused), `fast-refusal-kept` (refused after 15 s by the old rule, with or without a service), `service-stops-then-returns` (the limit is summed over two blocks: refused at 2 400 s, where the old rule never refuses).

## Tests

All expectations come from the independent Python oracle (`🐍️.py`, standard library only, reads only the fixture); `expected.json` is its output and `🐍️.py --check` verifies it.

| File | What it proves |
|---|---|
| `🧪️tests/⏲️service-held/🟦️.ts` | The oracle output equals `expected.json`; the shipped policy declares what the oracle models; holds, every scenario (old and new rule), the clock law, the en/de texts and a real `withHostCapacityV1` gate that refuses a request behind a running service after the limit, in both languages. |
| `🧪️tests/⏲️service-held/🦀️.rs` | Holds and the summed clock equal the oracle (Rust twin). |
| `🎫️gate/🚪️selection/🧪️tests/held.rs` | The real selection (`pick`) and `Bound` replay the incident in simulated time: old rule 28 805 s, new rule 1 800 s, en/de refusal and progress lines name the dev server with 1500 MB; every other scenario ends where the oracle says; the fast refusal text stays. |

Run with `repo test-file`:

```
repo test-file <selection/🧪️tests/held.rs> <🧪️tests/⏲️service-held/🟦️.ts>
```

## Result

`repo test-file` on the three new files plus the neighbours (`⛓️hold-and-wait` and its gate test, `🚫️unfittable-request`, `🪧️wait-notice`, `🧯️progress`, `🪫️declared-minimum`): all pass, and the selection library tests (34 of 35) pass, among them the incident replay through the real selection, the two Rust-twin tests of the oracle and the existing fast-refusal tests (`unfittable.rs`).

Two failures are not from this change:

- `notice::tests::waiting_lines_equal_the_retired_ts_client_in_both_languages` and the case `🧪️tests/🧾️blockers/🥒️.feature`: the uncommitted `waiting` template in the schema (not mine, absent at HEAD) now contains `{lane}{charge}`, which the Rust `Facts::line` does not fill yet (the left side of the assertion shows the literal `{lane}{charge}`). Someone is mid-way through adding the lane and charge terms to the native line.

## Observed live

While this was written, `repo test-file` itself sat in the old gate for about 25 min at "tool-query: wants 1 job(s), 512 MB" behind `interactive-service` grants (a dev mcp stdio run holding 1567 MB for hours, a dev server holding 800 MB), the situation this change bounds. The installed `repo` binary predates the change, so the live gate keeps the old behaviour until it is rebuilt and installed.

## Files changed

Schema and policy: `🌡️host-capacity/🧬️schema/🔣️.json` (policy fields, `waitingServices`, `memoryHeldByServices`, en and de), `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json`.
Rust: `📏️decision/⏲️service-held/🦀️.rs` (new), `📏️decision/🦀️.rs`, `🎫️gate/🚪️selection/bound.rs` (new), `🎫️gate/🚪️selection/notice.rs`, `🎫️gate/🚪️selection/policy.rs`, `🎫️gate/🚪️selection/🦀️.rs`.
TypeScript: `⛓️hold-and-wait/🟦️.ts`, `🎫️gate/🟦️.ts`, `📏️decision/🟦️.ts`.
Tests: `🧪️tests/⏲️service-held/` (new: `🟦️.ts`, `🦀️.rs`, `🐍️.py`, `expected.json`, `🧫️fixtures/🔣️.json`), `🎫️gate/🚪️selection/🧪️tests/held.rs` (new), `🎫️gate/🚪️selection/🧪️tests/🦀️.rs` and `unfittable.rs` (register the new modules, new `Choice::Held` arm, two helpers made visible).

## Decisions worth a second look

- The overall deadline is the summed service-blocked time (`serviceHeldMilliseconds`, 30 min shipped), not a flat limit on every wait: a request that waits behind short runs that do drain is still allowed to wait, as before. Say if you want a flat `maximumWaitMilliseconds` on top.
- `longLivedOperations` names `interactive-service`, `serve` and `daemon` in the shipped policy; no operation named `serve` or `daemon` exists today, so only `interactive-service` grants matter until one does.
