# Capacity: foreign double count and head-of-line blocking (2026-12-05)

Scope: the host capacity decision (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`) and the repo scheduler (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler`). Companion reports: `warden-victims-and-backpressure-2026-12-05.md`, `scheduler-writer-contention-2026-12-05.md`.

## Live before and after (16 GiB Mac, `repo capacity status --json`)

| | before (saved in the scratchpad as `before-status.json`) | after (`after-status.json`) |
| --- | --- | --- |
| available / floor | 6930 / 2048 MB | 6714 / 2048 MB |
| unmanaged charged against the budget | 12671 MB (the warden's foreign footprint) | 4096 MB (the interactive reserve of the policy; measured unmanaged is about 0.3 GB) |
| headroom | -7963 MB (status line: -8970 MB spare) | +544 MB (status line: 543 MB spare) |
| head `cargo-orchestration` 1536 MB | `memory` | `memory` (own grants hold 9.2 GB of the 10.2 GB budget; this is true, not an artefact) |
| the five requests behind it | all `queue-order` | all `memory`, and the 598 MB `test-file` request is `admit` (reason `shrunk`, 544 MB) |

Not reached live: the queued clients (pids 48589, 79825, 82786, 22814, ...) run the code they loaded hours ago, so they keep the old accounting until they restart; the gate also still holds heavy work while the warden keeps a suspended subject (level guard, `hold` true), which is the backpressure the task asks to respect. A fresh `repo capacity run --memory=300 --cpu=1 -- true` queued in the repo scheduler (position 15) for the 90 s I allowed and was cancelled by my timeout, so no new start was observed. The proof of the decision is the evaluation of the live snapshot above and the fixture tables below.

## Root causes

### 1. Foreign accounting double counted

`withUnmanagedHostV1` returned `max(total - available - managed, foreignMegabytes)`; the warden's foreign footprint (Claude app 4 GB, 496 other processes, compressed and swapped pages, file-backed memory: 12.7 GB) was a floor of the unmanaged figure. The decision then computes `share = (total - floor) - unmanaged` and `budget = share - committed`, while `observed = available - floor - unrealized` uses the kernel's `available`, which already excludes everything that is resident. Without the floor both limits are the same number (`budget = available - floor - unrealized` when the unmanaged figure is `total - available - managed`); with it the budget subtracted 12.7 GB from a machine that had 6.9 GB available: headroom -8 GB, and the head of the line waited for `memory` for ever.

Fix: one source. The unmanaged figure is `total - available - managed` (never below the authored interactive reserve); the warden's foreign figure stays in its state for the warden's own guard, the status "largest consumers" line and the trend, and nothing in admission reads it any more. The interactive reserve (25 % of the host, 4096 MB on 16 GiB) is an authored policy and stays: it is the memory kept for the desktop to grow, not a second subtraction of what it holds.

### 2. Head-of-line blocking

Two cooperating rules turned every request behind a head that does not fit into `queue-order`: the head of the line (`wait.headOfLineMilliseconds`, 60 s) lets a later request pass only when the head would also fit now (a condition that cannot hold while the head waits), and the barrier of a head that `drains` (fits once all our grants have ended) is strict from `backfill bound` (30 to 300 s) for good. A head that only a long-running grant can free (here the 23701 s interactive service and two cargo grants of 1 to 2 hours) therefore reserved the room for ever while the room it reserved was not even free.

Fix (bounded EASY backfill): the strict reservation ends once the head waited `wait.starvedMilliseconds` (1800 s in the shipped policy; no schema change, the existing optional field, `Infinity` for policies without it, so the neutral fixtures and every other oracle are unchanged). From then on a request that fits runs ahead of the head only while it fits beside the head once every grant that ran when the head arrived has ended: `min(drainedRoom, drainedBudget) - head - committed(grants admitted since the head arrived) - requests admitted in this round`. The head therefore still starts no later than the end of those grants whatever runs ahead, and a head that is itself admitted in the evaluation keeps the old order for the rest. Before the bound nothing changed (backfill window, strict reservation, aging, interactive-ahead, top).

Warden backpressure is unchanged where it already worked (the gate holds every heavy request while the warden holds, before the decision is consulted) and was added where it was missing: the repo scheduler started jobs beside running ones while the warden was suspending work. `SchedulerHostV1.shedding` (read from the fresh warden state by `hostWardenSheddingV1`: hold and (danger or suspended subjects)) stops every start beside a running job; with nothing running a start is still allowed so the scheduler cannot deadlock.

### 3. The repo scheduler had the same shape

`decideTickV1` backfilled a head that does not fit only while it waited less than `agingMs`; after that it reserved strictly for ever. Now: backfill before `agingMs`, strict reservation until `2 * agingMs`, then jobs that fit beside the head once every job started since the head was submitted has ended (`newer + job + head <= budget`); a `top` head never yields.

## Files changed

Host capacity (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`):

- `📏️decision/🟦️.ts`: `withUnmanagedHostV1(host, ledger)` (no foreign argument), `hostReservationEndMillisecondsV1`, barrier `soft` window and head-of-line yield in `decideHostCapacityV1`, docs.
- `📏️decision/🦀️.rs`, `📏️decision/🎫️queue/🦀️.rs`, `🎫️gate/📖️status/🦀️.rs`: Rust mirror (`with_unmanaged` without foreign, `reserve_end`, line yield, barrier soft window).
- `🎫️gate/🟦️.ts`, `🎫️gate/📖️status/🟦️.ts`: no foreign argument (`foreignOf` removed).
- `🛡️warden/🟦️.ts` (`hostWardenSheddingV1`), `🛡️warden/🔁️loop/🟦️.ts` (doc of `foreignHostMegabytesV1`).
- New tests: `🧪️tests/🪑️foreign-accounting/{🟦️.ts,🐍️.py,🧫️fixtures/🔣️.json}`, `🧪️tests/🪑️head-yield/{🟦️.ts,🐍️.py,🧫️fixtures/🔣️.json}`.
- `🧪️tests/🚏️idle-reservation/{🔣️.json,🐍️.py,🟦️.ts}`: the two "head of the line" cases get a per-case `waitedSeconds` (600 s of the planner) so they still test the strict reservation; their oracle and the TypeScript reader apply it (no expectation changed).

Repo scheduler (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler`):

- `🟦️.ts` (`decideTickV1`, `SchedulerHostV1.shedding`), `⏱️tick/🦀️.rs` (same rules, `shedding` argument), `🔒️writer/🦀️.rs` (passes `false`: the Rust writer only serves `repo scheduler cancel|prioritize`; every admission path through the TypeScript store passes the real value), `💾️store/🟦️.ts` (reads the warden state per transaction).
- `🧬️schema/🔣️.json` (`Scenario.sheddingWindows`), `🧪️tests/🐍️.py` (oracle: head yield, shedding windows), `🧪️tests/🧫️fixtures/🔣️.json` (3 scenarios, starts recorded from the oracle: `aged-head-backfill-yields`, `aged-top-head-never-backfilled`, `shedding-holds-starts-beside-running`), `🧪️tests/🟦️.ts` (2 new tests, the existing aged-head test split into the strict window and the yield).

## Tests (language agnostic, oracle in Python, never the TypeScript code)

- `🪑️foreign-accounting`: 6 host tables (the live stall, the same host with foreign 0, idle host, plenty, tight 2500 MB, 32 GiB) give unmanaged, headroom, binding limit and a verdict per request equal to the oracle; a gate test admits a 2000 MB request on 6930 MB available while the warden publishes 12671 MB foreign (the old figure left 1665 MB). 3 of 3 pass.
- `🪑️head-yield`: 7 cases over the phases of a head's wait (10 s free backfill, 45 s and 1799 s strict, 1801 s yield, the live 3538 s, room-bounded backfill 2952 MB beside a 5000 MB head, no room beside a 7900 MB head) equal the oracle; reservation end, strict windows and `hostWardenSheddingV1` cases. 4 of 4 pass.
- Scheduler: corpus (21 scenarios), the 80 seeded random scenarios against a live run of the oracle, the two new tests: 37 of 37 pass.

## Verdicts

Run as plain scripts with the pinned bun (`bun test ./<file>` per file, one at a time; 101 host-capacity files and 20 scheduler files):

- Scheduler: all files green except the harness-bound `🛫️single-flight/🟦️.ts` (needs `SEMIO_TEST_ARTIFACT_DIR`, present only under `repo test-file`; 13 of 15).
- Host capacity: every decision suite is green (starvation, backfill, hold-and-wait, overcommit, priority, upgrade, blockers, lend, lent-backfill, roster, sqlite oracle, gate, warden-hold, unmanaged, reserve, idle-reservation, plan-decline, handover, essential, quiet). Failing files that do not touch this change: `🛡️warden/🧪️tests/🟦️.ts` (8) and `🚨️swap-churn` (1) (the warden loop expectations the previous report already flagged), `🌤️followup` (1, sample-file reuse), `📐️estimates` (1, language lines), `🦀️cargo-grant` (3 + 1, `tomllib` missing in the test Python 3.9), `🪤️foreign-row` (1, the Grant schema fingerprint changed by another edit). None of them reads the decision I changed; I did not fix them.
- `repo --help` works. Rust: `repo cargo check -p semio-framework-repo-cli` was submitted once, stayed at position 15 of the repo scheduler for about 10 minutes (8 running, most of them this agent's own cargo jobs) and was cancelled by me by exact pid: the Rust edits are not compiled.
- The shipped policy numbers are unchanged; `starvedMilliseconds` 1800000 now also ends the reservation of a head. If 30 minutes is too long, lower that one number (it also bounds the `starved` refusal of infeasible requests).

Not verified: the Rust mirrors compile (reviewed by eye against the neighbouring code: same helpers, same types) and equal the TypeScript decision under `SEMIO_NATIVE_CAPACITY_EVALUATOR`; the live `repo capacity status` already runs the new TypeScript decision (headroom +544 MB), so the Rust fast path is evidently not the one the installed launcher used; the gate behaviour of already queued old clients (they need a restart); a real start of a backfilled job on the live gate (the warden held while it had a suspended subject).

## Follow-up: interactive-service first (preview handoff, 2026-12-05)

Symptom: the 768 MB `interactive-service` of norm-preview waited 430 s behind aged batch `command`/`cargo` requests (2048/2080 MB) until it was prioritized by hand.

Root cause: the request is class `interactive`, but a batch request that waited `wait.agingMilliseconds` is promoted to `interactive` too, and within a class the starving (oldest) waiter goes first; the aged batch heads then also formed the line and a barrier whose `aged` flag switches off `interactiveAhead` (it only lets interactive requests that are not themselves aged pass). So an interactive service was ranked behind, refused as `queue-order`, and could not use the room the interactive reserve keeps back although that reserve exists for it.

Fix (`📏️decision/🟦️.ts`, mirrored in `📏️decision/🎫️queue/🦀️.rs`): `hostServiceWaiterV1` (operation `interactive-service` with the class `interactive`, as `repo capacity run --operation interactive-service` writes it) ranks as `top` in `orderHostWaitersV1` (ahead of every batch and every aged-promoted request), never waits behind the line or a barrier (`ahead`), and its budget room is raised by the reserve slack `max(0, reserve - measured unmanaged)` for itself only (the slack is not handed on to later requests). Hard stops (critical pressure, swap stop) and the warden hold still apply, so backpressure is respected. Not done: preempting running batch grants for a service; the warden already treats services as no victims and the service now takes the reserve instead.

Test (`🧪️tests/🖥️service-first`, oracle `🐍️.py`, fixture `🧫️fixtures/🔣️.json`): a service arriving after batch waiters of 600 s and 500 s is admitted first when only it fits (case 1), first among all when everything fits (2), via the reserve when the budget is 28 MB short (3), and waits when the kernel has less than it needs (4); 3 of 3 pass, and the same cases fail (2 of 3) when the service is sent as a plain `command`, which reproduces the outage.

Suites after the change (plain bun scripts): all decision suites are green. Failing for reasons outside this change (seen while other agents edit the gate): `📏️decision/🧪️tests` "unit growth of a live parent" (fails identically with the service rule switched off), `♻️pid-reuse`, `🔐️ledger-update`, five tests of `🚪️gate` (wait markers), `🧭️liveness`, `🪧️wait-notice` (grant ledger reading and wait markers), plus the earlier warden, cargo-grant and foreign-row failures.

## Rust compile

The coordinator's patch `charge.unrealized(row, observed(row))` is correct: the TypeScript `unrealizedOf` is `retainBounded(aheadOf(max(0, reservation - (observed ?? 0))))`, so `held` is the observed memory with 0 when unobserved, which is what `observed()` returns. The first compile attempt ended in the 3000 s timeout of my wrapper while queued; a new one with the service edits is `cargo3.out` in the scratchpad.
