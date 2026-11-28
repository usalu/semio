# Evidence: why the `ready` worker was ended with status 137 every 5.5 minutes

## What was measured

Sidecar log `.cache/f/sidecars/build-agent.log` (110 kills of 2026-11-27 12:01Z to 2026-11-28 11:10Z, `build-agent.log.1` holds none):

| Fact | Value |
|---|---|
| Kills | 110 (`ready ended with status 137`), every one preceded by "wrote nothing for 90..94 s (3 missed beats)" |
| Gap between two kills | median 340 s, 62 of 109 gaps in 330..345 s, minimum 225 s |
| Age of the child at its kill | median 339 s, minimum 210 s |
| Settings | beat of a working state 30 s, `silentBeatsMaximum` 3, child grace 180 s, cooldown 300 s |

The spacing is the signature of the watchdog itself: grace 180 s is over, the record is already older than 90 s, the only thing that still keeps the launcher
from ending the child is the 300 s cooldown after the last kill, plus the 5 s poll and the restart (about 335..340 s). A healthy child is never silent for
90 s after it is allowed to be judged; these were silent when the first look was permitted, and killed at once. Between two kills the records were
never judged again, so the numbers say nothing about how long each silence really was; they say it lasted at least as long as the cooldown.

Live sampler (`ready-sampler.py`, 1466 one-second samples over 24 minutes while the old code ran; children lived 1..4 minutes because other lanes restart the
role for edited code): the record `ready.json` stayed younger than 7.2 s all the time in state `running`, the supervisor was never in an uninterruptible
state for more than a sample, the NFS store (`/Volumes/semio-store`, server 192.168.178.70) answered a probe write in a median of 88 ms, p95 334 ms, maximum
1.6 s (6 of 1466 above 1 s). The machine is therefore not stopped or swapping to a standstill, and a stalled store is not the cause of 90 s of silence
(1.6 s at worst).

## What the code does

* The record `ready.json` is renewed by `status.update` (on a state change or a new log line of the stage, coalesced to 5 s) and by `status.heartbeat`.
* `heartbeat()` is called by timers only in the phases heal, image relief, space recovery and inode sweep, and in the main stage phase only from
  `onActivity`, which `checkpoint` calls when the stage watch saw progress (`stallAt > reportedActivityAt`).
* A stage can legitimately be alive and make no measurable progress: the project graph read ("Reading the project graph slice (394 s)", 10 GB peak), a wait for
  the capacity gate, an adopted stage whose log is quiet. The stage watchdog treats those as live (`capacityLive`, `readyReadingLiveV1`) and does not stop the
  stage, but no progress means no `onActivity`, so no heartbeat, so the record ages to 90 s, and the launcher ends a supervisor that is healthy.

This is hypothesis 3 of the order (heartbeat tied to work progress). It is the cause that the code and the kill signature support; the step that was quiet at each kill was not recorded by the old code, so the exact step per kill cannot be named after the fact (the new wedge note records it from now on). It is a design fault independent of any single step: whenever a step is long and quiet the
record falls silent. Hypotheses 1, 2, 4 and 5 were checked and are not the cause:

* Blocking synchronous steps: `ps -A` takes less than 10 ms here, the record writes are 1 KB; yet the stage poll called `spawnSync("ps")` every 5 s on
  the event loop, which would stall under load. It is asynchronous now.
* Event-loop starvation by sweeps: the ticket-output sweep is asynchronous with a deadline (see `🩺️liveness.md`).
* Window shorter than legitimate steps: the 90 s window is right for a timer-driven beat; it is wrong only for a beat tied to progress.
* `nice 10`: the record never aged in 24 minutes of sampling with that priority.

## What the fix measures from now on

* `ready: event loop stalled for N ms ... busy in <stack>` lines (loop lag watch with the sampling profiler) say which step blocks the loop.
* `ready-beat.json` (`.cache/f/ready/`): the heartbeat thread writes `{pid, atMs, loopAgeMs}` every 5 s; the launcher logs
  `... but its heartbeat thread and its event loop are alive ... [record: state/stage]` when it leaves a silent record alone, and the wedge note
  `ready-wedge.json` carries `state` and `stage` of the record when it does end one.

## After the fix (live)

Takeover through the existing deferred handover (no service was killed by hand): the ready child that started at 11:45:43Z already ran the fixed code (beat thread, liveness timer).

| | Before | After |
|---|---|---|
| Kills (`ready ended with status 137`) | 110 in 23 h, one per 5.5 min | 0 from 11:10:42Z (the last old kill) to 12:16Z; total still 110 |
| Longest child life | 4592 s, but median 339 s at its kill | one child ran 11:45:43Z..12:13:16Z (27.5 min) until the next code edit replaced it by handover, state `running`, stage `workspace`, record never older than 7 s |
| Beat | none | `.cache/f/ready/ready-beat.json` every 5 s, loop age under 1 s |

What the loop-lag watch measured in that window (the residual blocking, none of it near 90 s): `writeFileSync`/`renameSync` of `ready.json` and of the
fleet-store mirror files on the NFS store 0.4..1.8 s (the status writer itself, `readyWriteStoreFileV1`), `statSync` in the metrics publication up to 4.3 s,
`lstatSync` in the partition census 0.4..0.6 s, `readFileSync` in the pool metrics 1 s. The code mirror writes and the ticket-output sweep walk that showed up in
the first minutes are asynchronous now. The remaining ones are open points: with the beat thread they can no longer cause a kill.
