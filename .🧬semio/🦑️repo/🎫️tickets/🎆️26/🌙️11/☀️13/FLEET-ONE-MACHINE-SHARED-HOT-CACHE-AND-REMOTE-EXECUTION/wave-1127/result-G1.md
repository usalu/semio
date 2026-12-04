ready to land: /Users/ueli/semio-wave-sp/1203/G1/stage (stacked on N2: contains N2's 17 files as base; queue line `G1 <stage> U1b,U3,N2`, N2 must land first or G1 supersedes its copies)

# G1 (1203): "scheduler lost the job runner" — cause, typed report, high-water sizing, in-place growth

## Findings
1. The error is raised by the scheduler ticket client (`🎟️ticket`), not by the memory gate. It fires when the runner's own heartbeat finds its ticket no longer running: `decideTickV1` declared the runner lost. Journal evidence (`~/Library/Caches/semio/scheduler/log.ndjson`): ticket d6352bb5 heartbeated every 23 s until 14:34:07 then was lost at 14:37:32; 9a0143b9 never heartbeated for 318 s after start. So the runner process was silent for >90 s (`heartbeatTimeoutMs`) while alive: a blocked event loop (synchronous `ps`/`spawnSync` probes and a multi-GB synchronous collect in the graph step at load 90-150), not a refusal. A silent live process was treated like a dead one, and the error carried no cause.
2. The "3243 MB live of 1659 MB grant" line is the in-process footprint gate (`relievedLive`): it only collects, shrinks and slows new work; it never kills. Warden: `grantOver` can cancel a granted subject above its grant when the host is not `spare` (warden cancel records exist); the scheduler never looked at them, so a warden end looked like a silent loss.
3. Sizing fault: on the live basis the gate declared only the peak FOOTPRINT (2002 MB) as the run's need, not the live peak (3243 MB). The class learned 2002, hence "sized at 37% from 1 earlier run". No per-step high-water existed, and the "alone/grow" machinery (`handle.grow`, fair-queue upgrade) was never triggered by a declared need.

## Changes
- Typed lost cause (scheduler, schema-first): `lost` event gets `cause` (owner-gone | silent | warden), `silentMs`, `detail`; the finished job keeps `reason` `lost:<cause>:<seconds>[:<warden reason>]`; `schedulerTicketStateV1` returns it; the runner's error (`lostRunnerErrorV1`) says it in en/de ("its process is gone", "silent for N s although its process lives", "the host warden ended its process (reason grant…)"). Store host port `endedBy` reads warden cancel records (own pid, then its tree, last 15 min).
- `liveSilenceMs` (900 s) policy: a runner whose process is verified alive (same pid+start) keeps its job past 90 s; a gone process is still lost after 5 s (N2). Unverified owners keep 90 s.
- Footprint gate declares `max(peak footprint, peak live)` on the live basis.
- New `host-capacity/📈️high-water`: per-step high-water record (file per step, atomic, 7-day retention, +10 % margin), `highWaterFloorV1` feeds the sizing floor of the next grant (repo `host-capacity/🟦️.ts`, `scaleHostRequestV1(..., floor)`), recorded in `learn` from the declared need. `decideGrowthV1` decision table (stay | grow | queue | exceeds; only an unsatisfiable need is refused, typed en/de line).
- Gate holder (`holdHostGrantV1`): `needWatcher` reads the declared need; when it exceeds the reservation it decides, says one line, and calls the existing `growInPlace` (fair queue, keeps position). `exceeds` is told once and nothing queued.

## Proof (mirror of real copies, no symlinks; load 55-105, nice 19, single files)
- lost-cause test: 5 pass (400-case table equals independent Python incl. cause and reason code; warden reason reader; en/de texts). owner-liveness (N2, adjusted for the live bound), heartbeat, completion: pass. Scheduler main suite 33/34: the one failure ("watcher sees the progress", timing) fails identically on unmodified live code; one test updated for the new `reason` field.
- high-water suite: 7 pass (note/floor/decide tables vs Python 500/500/600 cases, file name independently hashed). Wiring suite (real gate): 3 pass; the two grant tests FAIL on the live gate (verified), pass with the stage.
- footprint declare: new live-basis test + Python model passes (fails on live code); one older test there (`useEnvironmentGateV1`) already fails on live.
- Regression, real gate/estimates: need 6, in-place-growth 8, growing-holder 4, own-pid-growth 7, upgrade 11, idle-grant 5, idle-reservation 7, gate 35 (stage, 3 runs; two earlier red runs were two bun runs sharing the real directories), repo host-capacity shrink-grant 2, memory-fit 4, unit-growth 10, unsatisfiable 13.
- tsc over touched files: no errors in them other than the missing bun/node types of the mirror.

## Not done / risks
- Rust twin of the tick (`⏱️tick/🦀️.rs`) has no `ownerOf`/`endedBy`/`liveSilenceMs` (as in N2).
- Sizing floor in repo `host-capacity/🟦️.ts` has no dedicated end-to-end test (`🌱️grow` could not be run in the mirror); covered by the high-water floor table plus unchanged memory-fit/shrink tests.
- Not reproduced end to end under load 90+; the live-runner bound trades faster takeover of a truly wedged live runner (15 min) for no false loss.
- The in-process 3 GB graph heap itself is not reduced here.
