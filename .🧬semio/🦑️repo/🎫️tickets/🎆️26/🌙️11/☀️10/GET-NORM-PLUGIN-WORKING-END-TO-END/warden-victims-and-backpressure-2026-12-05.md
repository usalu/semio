# Warden victims and backpressure (2026-12-05)

Scope: the host memory warden (`🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden`) and the two admission points that must agree with it (capacity gate, compile broker).
Evidence: `~/Library/Caches/semio/host-capacity/warden/alarms.jsonl` (701 alarms, 2026-12-04 19:38 to 2026-12-05 02:57) and `repo capacity status`.

## What the alarms say

- 355 suspensions hit 236 distinct subjects. 345 of them were at level guard with trigger `pressure` (kernel pressure `warn`), median available memory 3203 MB against a guard line of 1638 MB. Suspending does not relieve that pressure, so the level never fell.
- Suspend to resume gaps: median 46 s, 51 of 302 pairs under 10 s, 173 under 60 s.
- Subject `540` (`bun script.ts dev mcp stdio os`, the `repo mcp`/OS MCP entry with its reaper `627` and `semio-os-mcp stdio` `1117` below it) was suspended 22 times, the last at 02:52:52 (kind `granted`, 616 MB).

## Root causes

### 1. MCP servers suspended

1. The idle `command` grant of pid 540 is charged 0 MB by the capacity ledger (idle charge, `idleHostMegabytesV1`), so the capacity side already does not count it. The warden still turned the holder into the synthetic subject `granted` with a grant of 0 MB.
2. That subject was measured by footprint (616 MB: mostly compressed pages, 9 to 50 MB resident), so it ran "above its grant" by 616 MB, past `grantOverMinimumMegabytes` (512). `grantOver` made it `crossed`, which (a) raised the level to guard while the host was otherwise quiet and (b) sorted it first in the victim list.
3. `suspendable` judged the footprint (`megabytes >= victimMinimumMegabytes`), not what a suspension can free (the resident part), and had no relation to the size of the deficit.
4. The signal scope of the subject is its whole tree, so one SIGSTOP stopped the MCP entry, its reaper and the stdio binary together. Nothing in the warden knew what an MCP or stdio server is.

### 2. Thrash (242 suspensions, 221 resumes)

1. Resume was triggered by `calmTicks >= 3`, about 1.5 s of calm. The kernel pressure flickers `warn`/`normal`, so every flicker resumed what the previous tick had suspended.
2. The anti-flap damping (`flapMaximumSuspensions`, `resumeHoldSeconds`) is per subject id; the work is many short-lived processes (236 distinct ids), so it never triggered. At guard a damped subject was only skipped, never cancelled for requeue.
3. Admission already had a guard to admission link, with two holes:
   - Capacity gate (`heldByWardenV1` / `hostWardenHoldsV1`): at level guard any request whose need leaves `available - need >= guardMegabytes` passes (`fits`). With 3.2 GB available a 1.5 GB request fits although the warden was suspending in the same second.
   - Compile broker (`availableAdmissionV1`): the first unit of every build (`granted`, the parent grant is its reservation) starts "whatever the warden level is", even at danger. Eight builds meant eight such starts, each then suspended or cancelled.

## Changes

Warden (schema first, then code, Python oracle and fixtures):

| Change | File |
| --- | --- |
| New `Services` patterns (MCP command words, `repo mcp`, `semio-os-mcp stdio`, argument `stdio`); new policy numbers `victimDeficitBasisPoints` 1000, `victimGrowthMegabytesPerMinute` 128, `victimGrowthWindowSeconds` 10, `resumeCalmSeconds` 20; subject fields `service`, `residentMegabytes`, `growing`; `Previous.calmMilliseconds`; texts of cancel reason `guard` (requeue) | `🛡️warden/🧬️schema/🔣️.json` |
| `markWardenSubjectsV1` (service by scope, resident part), `growingWardenSubjectsV1`; `decideHostWardenV1`: services are no victims and a stopped service is resumed, guard suspends by resident part with a floor of `max(victimMinimum, 10% of the deficit)`, growing subjects first, resume only after 20 s unbroken calm and only a subject that was suspended for at least 20 s, no new suspension within 120 s of any resume (or in the tick of one, or of a subject suspended twice): the youngest cancellable subject is cancelled instead (reason `guard`, owner requeues, at most one per 30 s) while the host is below the resume line; `grantedWardenSubjectsV1` ignores grants that book 0 MB; `hostWardenHoldsV1` holds at guard while the warden has suspended subjects | `🛡️warden/🟦️.ts` |
| The loop marks and flags every tick and keeps `calmMilliseconds` and `cancelledSeconds` | `🛡️warden/🔁️loop/🟦️.ts` |
| Compile broker: a granted unit waits at danger, and at guard while the warden holds suspended subjects (`wardenShedding`); only the stall rescue (`forced`) starts it then | `📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` |

Tests (the expectations are written by the Python oracle, never by the TypeScript code):

- `🛡️warden/🧪️tests/🐍️.py`: oracle mirrors of every change (`decide`, `granted`, `holds`, new `marks` and `growings`).
- `🛡️warden/🧪️tests/🧫️fixtures/🔣️.json`: 16 decision cases (victim table, oscillation, resume hysteresis), 3 hold cases, 1 idle-grant case, 2 marks cases, 2 growth cases; two existing inputs were adjusted without changing any expectation: the 7 subjects of the per-tick-maximum case grew from 10 to 100 MB (a 10 MB subject is now no victim) and five calm-resume cases were suspended for 30 s instead of 10 s (a resume now needs 20 s of suspension).
- `🛡️warden/🧪️tests/🦺️victims-and-backpressure/🟦️.test.ts`: victim table invariants, marks and growth parity with the oracle, critical guard blocks gate and broker, tick that suspends leaves a holding state, ten minutes of 3 s flicker produce no suspend/resume cycle.
- `📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🧯️available/`: oracle, schema and corpus (one case flipped, 6 added).

## Not changed on purpose

- The capacity ledger keeps charging an idle grant 0 MB (the shrink the task asks for already exists, `idleHostMegabytesV1`). The warden no longer treats such a grant as a subject. Releasing the grant file of an idle `repo mcp` is the holder's job and was not touched.
- Danger keeps its cancel order (largest end first); services are removed from the pool, nothing else changed there.

## Verdicts

Verified (pure code, run with the pinned bun runtime as plain scripts, because the capacity queue never admitted the suite, see below):

- Oracle: `python3 -I 🐍️.py --check` passes; all 228 decision, 17 hold, 4 granted, 2 marks and 2 growth cases of the fixtures equal the TypeScript result.
- New test file `🦺️victims-and-backpressure/🟦️.test.ts`: 8 of 8 cases pass (executed through a minimal `bun:test` shim in the scratchpad, the imports and the oracle are the real ones).
- Admission corpus `🧯️available`: 66 of 66 cases equal the TypeScript result and the Python oracle.
- Syntax of every changed TypeScript file parses.
- Live: the machine warden restarted itself on the new sources at 03:08 (code digest `154716d8b9b0b72d`, no `tick failed`); in the 35 minutes since then it suspended 1 granted subject once and never touched pids 540, 627 or 1117 (all running); before the change it stopped 540 22 times in 8 hours.

Not verified:

- `repo capacity run --memory=1024 --cpu=1 -- repo test-file .../🦺️victims-and-backpressure/🟦️.test.ts` stayed queued for 35 minutes at position 11 to 12 and was cancelled by me; the unchanged suites (`🧪️tests/🟦️.ts`, `🚨️swap-churn`, `🧯️out-of-memory-replay`, `🧘️healthy-paging`, the admission suites) were therefore not run under `bun:test`. The loop level tests of `🧪️tests/🟦️.ts` (damping, resume timing) may need their numbers adjusted: a damped subject is now cancelled for requeue below the resume line, a calm resume needs 20 s of suspension. Nothing in the repository was edited to anticipate that.
- Why the queue stalled (separate defect, not touched): the head of the queue (`cargo-orchestration`, 1536 MB) waits for reason `memory` with 6.7 GB available because the budget subtracts the 12.7 GB the warden reports as foreign (Claude app, 485 processes) from the memory above the floor (`headroom -7628`), and every other request, even 598 MB, waits for `queue-order` behind it. Work-conserving admission of requests that fit does not apply there.

## Follow-up: the graph service (2026-12-05 04:15)

Cause: the service starts as a `bun --eval` loader (command ends in `service host run`) that claims its standing grant only after it is up. In between the warden saw an heavy root without a grant, asked the capacity gate for a claim (queued behind compile work) and cancelled it as `unadmitted` after 20 s (records `9124`, `10089`, `56243` between 04:07 and 04:12).

Fix: `Services` gained `service host run|start`; `markWardenSubjectsV1` also marks a subject whose ancestor is a service (the loader children); the loop marks before `flagUnadmitted`, and `unadmittedWardenRootsV1` skips services, so the service is never claimed for, refused, suspended or cancelled and needs no grant or slot; at danger only compile work is shed. Fixtures: 1 marks case, 1 unadmitted case; test `the graph service needs no capacity grant` (9 of 9 pass in the shim run, oracle parity 228 decisions, 3 marks).
Result: `repo service host start` succeeded (pid 63491), `repo service host status` shows the service running and idle, no cancel record since 04:12. The coordinator's queued `capacity run ... service host run` no longer existed as a process, nothing to cancel.
