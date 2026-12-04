ready to land: /Users/ueli/semio-wave-sp/1203/K1/stage

# K1 (wave 1203): test files of a gate queue for capacity once, in order, under one deadline

## Root cause (U1b, `land-U1b.txt`, rc=3)
- `landTestFilesV1` (land gates) ran each test file as its own `repo test-file` call with `capacityWaitMs = gates.grantWait.milliseconds = 120000`. Every file asked the host capacity gate afresh (`arrivedAtMs = now`), so it queued behind every request that arrived meanwhile, and a file that waited 120 s was dropped as "NOT RUN (capacity)".
- The log shows 7 file attempts in two gates (suite-law: 3 files, tests: 4), each cut at exactly 120 s (840 s of waiting, no test ran). The wait lines say why: `swap is crowded`, `memory pressure is raised`, `an earlier request is still waiting and holds the next reservation ... behind semio-framework-3d-testing-support (1536 MB)`, with 1.6 to 6 GB spare against a 512 MB need and load 38-53. The same host admitted the 4096 MB typecheck after 33 s in the same run, so the waits are transient host states, not a lack of room. No file was ever offered to the fleet once local capacity was short: the fleet is asked once per gate up front (`no-idle-machine`) and never again.
- Running time was never charged for the wait (the runner times from the grant), but the gate's own bound turned the wait into a refusal; and German wait lines (`[capacity] wartet seit`, `zugelassen`) were not even seen by the gate's tap.

## Fix (schema first, bilingual, wired into the real call sites)
- Policy `gates.grantWait` (`🚉️land/🔣️.json` + schema): `milliseconds` (120 s per file) is replaced by `deadlineMilliseconds` 2700000 (45 min of waiting in total per gate run; the time a file runs never counts), `progressMilliseconds` 30000, `offloadAfterMilliseconds` 45000, plus German wait/admitted markers and the `repeated` markers.
- New pure module `🚉️land/⏳️grant-wait/🟦️.ts` (`landGrantWaitV1`): total wait, remaining deadline, offload due, progress due.
- `landTestFilesV1`: one queue for all files. The gate takes its place when its first file asks and every later file asks from that place (`capacityQueuedSinceMs` -> `TestFileCapacityWaitV1.queuedSinceMs` -> `request.queuedSinceMs`), so newer arrivals never overtake a landing that is half through its files (FIFO, no starvation). Each file is given what is left of the deadline as its own wait bound. A spent deadline reports the waiting file and all later ones expired (not run, not failed) without starting them.
- Host gate (`withHostCapacityV1`): a new request that carries `queuedSinceMs` queues at that time (at most `queuedSinceMaximumMilliseconds` = 3 h back, never in the future). The field already existed for growth requests; it now also gives a new request its place.
- Visible progress: every 30 s while a file waits the gate prints `tests: <file> (i/n) waits for a capacity grant in its place of the line since N s (R s of D s left); <latest wait line with position and holders>` (en/de, `tests.queue-waiting`), wired through `landRunGatesV1` (`language`, `notice`).
- Offload when local capacity is short: after 45 s of waiting a file is offered to the fleet (`offload` -> `ports.remote` with that single file); a verdict ends its local wait (`capacitySignal` cancels the queue entry; the runner reports the file not run, never failed) and its lines/failures are merged (`tests.offloaded`, en/de). Before, the fleet was asked only once at gate start, when no machine was idle.
- Runner (`🔬️test-file/🏃️run`): `capacityQueuedSinceMs`, `capacitySignal` ports. `tests.expired` text now names the capacity deadline instead of a per-file bound.

## Measure from U1b
| gate | file | waited | outcome then | outcome now |
|---|---|---|---|---|
| suite-law | 3 files (process testing suites, platforms suites, build suites) | 120 s each | NOT RUN | keeps its place, waits (progress every 30 s), offered to fleet at 45 s, deadline 45 min per gate |
| tests | direct-tool-spawn, caching suites, build suites, testing suites | 120 s each | NOT RUN | same |
Total 840 s of fruitless waiting in 7 attempts; every wait line showed the host admitting other work within a minute (typecheck 4096 MB admitted after 33 s). With the new rule none of these files would have been refused before 45 min of accumulated waiting, and the later files would not have restarted behind newer arrivals.

## Proof
- New tests (bun, from a land overlay of the stage): `🚉️land/🧪️tests/⏳️grant-wait` (Python oracle, 13 vectors, policy rule), `🚉️land/🧪️tests/⏳️gate-queue` (wait past the old bound, one queue place, remaining deadline, progress en/de, fleet offload verdict/failure/refusal, spent deadline), `host-capacity/🧪️tests/🪪️queued-since` (real gate admission order equals the Python reading, 3 h cap, future claim), `🔬️test-file/🧪️tests/⏱️running-budget` (new test: queue time handed to the wait and the request, cancelled wait is not-run).
- Updated: land `🧪️tests/🟦️.ts` (stuck file scenario), `⏳️capacity-not-run`, `🪧️first-wait-line` (new rule shape).
- Result: 81 pass, 2 fail on land `🧪️tests/🟦️.ts` + running-budget; the 2 failures (`a real scheduler holds Cargo test-file ...` needs a ticket artifact dir, `a real suite child receives preparation time ...` speed-scaled budget 7.7 s vs 4 s) fail identically on the live tree. Land `🧪️tests/🟦️.ts` alone: 73/73 pass with `--timeout 120000` (under load 80 its default 5 s timeouts fail 11 tests on the live tree too).
- Stage-restricted typecheck (12 scripts, nice 10): 10 errors, all pre-existing and outside the changed lines (publication.test.ts, component-pass SEMIO_OFFLOAD, run/🟦️.ts:120 `directory`, running-budget lines 106-126); none in changed files' new code.

## Notes
- Stage files overlap with queued stages T1, H445A0c, H469, H448a5, H419r, L5, G1, H461, H478, H440e, WR1 (gates, texts, schema, host gate); K1 is queued at the head because it blocks every land, the others rebase onto it.
- No queue line `U1c` exists (U1c is the running land), so the K1 line was inserted as the first line.

## K1b (after refusal in batch B170558)
Stage-caused reds, all in files K1 touches (a touched file is never excused): run/🟦️.ts TS2339 `selection.directory` (live meanwhile fixed it; K1b is rebased onto the current run and running-budget files), running-budget "a real suite child receives preparation time" (execution budget is speed-scaled, 8.2 s vs the fixed <4 s bound: now compares with a run without preparation and requires exactly +2000 ms), and two TS2532 in my new assertion (fixed). Not stage-caused: bench preview/bench tests (H480b), ci-report plan test (P1), test-file "declared selection" test (fails on live: `owner` undefined), TS2769 publication.test.ts and component-pass SEMIO_OFFLOAD (live; LR1tc). Re-proof at nice 10: stage typecheck leaves only those two live errors; touched tests pass except the ticket-artifact-dir test of running-budget (harness) and the real-compiler land test that exceeds its 180 s under load (it passed in the batch).


## K1c (12/03)
- Rebased onto current live; added "rebooking" to the name union in host-capacity decision/formatHostCapacityV1 (fixes upgrade TS2345 135,43).
- Suite tables: new test files sit under existing suite trees (land, test-file, host-capacity); the three routing tests fail identically on live without this stage, so no registration is needed.
- Live reds, not stage: publication.test TS2769 (LR1tc), component-pass SEMIO_OFFLOAD (TC1), three TS2783 in host-capacity decision/tests (pre-existing, only surfaced as importers).
