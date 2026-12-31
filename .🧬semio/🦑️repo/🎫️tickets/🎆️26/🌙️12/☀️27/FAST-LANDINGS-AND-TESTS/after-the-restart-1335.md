# After the restart of 31 December, 13:35

## Disk of the hub

Measured:
- 13:35 23,609 MiB free; 13:46 about 24,400; 13:51 24,223; 13:54 24,198. `quiet` stays until 28 GiB.
- 425 `.gone-…` folders cleared by 13:48, about 0.65 GiB gained. Old copies are file clones: a folder of 28,000 entries gave about 230 MB.
- Large holders: Docker data 70.1 GiB, `.git` 12.4, `~/Library/Caches` 7.7, swap 5.0. No local snapshots.

Inferred: the rest of the clearing gives 1 to 1.5 GiB. It does not reach 28 GiB.

Not found: the cause of the fall from 30 to 23 GiB.

Left alone: about 20 unused copies in `bounded-mirrors` that are not `.gone-…`; some belong to other sessions.

## Compared with live, 13:52

- Fit unchanged: sandbox steps 2 and 3, gate step 3, path modules, bundle 3 and its last steps, plain store, the eight programs.
- Already live, landed after 13:35: `a-foreign-owner-stop-first` (13:37), `images-of-gone-lanes-are-let-go` (13:51). The type check of the second was never finished and is owed afterwards.
- A base moved: `a-full-mac-keeps-its-last-mcp-program` (7 of 11 files), `a-worker-keeps-what-it-offered` (4 of 4), `lent-work…` (the worker), `gate-checks…` (6), `change-sets-are-told` (2). Not yet looked at whether the last three only stand on a stage that lands before them.
- Machines asked at 13:53: all 15 have what sandbox step 2 and graph switch step 2 ask for. Step 3 is refused by the receiver check until step 2 is live and has reached all 15.

## What must survive the end of the app

- `light-keeper.py` is the only one of my programs that has to. It was started again at 13:40 with parent 1. `status` and `add` both start it, so any session that asks for the status restarts it; which one did is not recorded.
- The type lanes, the disk watch and the give-way guards may end with the app: each can be started again from its list.
- A service of the machine is standing configuration of the hub. Not installed; proposed to the coordinating session.

## The moved bases, looked at 13:54

- `lent-work…` stands on sandbox step 3, `gate-checks…` on gate steps 3 and 4, `change-sets-are-told` on gate step 4 and `gate-checks…`. Every moved file is explained by that; nothing on live got in between.
- `a-full-mac-keeps-its-last-mcp-program` stands on `an-unchanged-mcp-program-is-not-built-again` with 6 of its 7 moved files. The seventh, `🎛️commands/🛠️dev/🟦️.ts`, has a base found neither on live nor in the stages looked at.
- `a-worker-keeps-what-it-offered`: none of its 4 bases found on live or in the 11 stages looked at. Its author has to say what it stands on.

## 13:56: the exception below 28 GiB cannot be used yet

- Allowed: single light runs on a copy that already stands, start at 23.5 GiB, stop at 23.0. No light copy stands (`turn-0`, `1`, `2` lost their records and are being cleared), would-promote always lays its own copy, and the keeper has no way to let one named run past `quiet`. Asked the coordinating session for: one new light copy (about 0.4 GiB, estimated), a pass by a file it writes, one would-promote copy at a time (cost not measured).
- Clearing brings no more room: 24,392 MiB at 13:46, 24,110 at 13:56, although about 330 folders went in between.

## Kill rule of 13:50, my scripts

- `give-way.sh`, `next-joint.sh`, `stop-own-tree.py` only list now; `end-27-after-11.sh`, `swap-24.sh` run no more. `pool-accept.py` calls `stop-own-tree.py` and so no longer ends what it started; pools are forbidden at present, it needs its own process group before it is used again.
- `light-keeper.py` and `take-out.py` end the process group of a run they started, checked by pid and start time.
- `bounded.py` computes the descendants of its own process group, checked by pid and start time. It never follows a parent, so it cannot reach the app. Kept as it is; by the letter of rule 4 it is a computed tree.

## To be taken up later

- 294 Python counterparts beside tests are named by no program text (`play-on-the-fleet`, count by text search). Proposal: a test that fails when a `🐍️.py` beside a test is not started by it.

## 14:00: allowed by the coordinating session, and installed

- One new light copy (`turn-0`, stop above 1 GiB), a named pass, one would-promote copy at a time (stop when more than 500 MiB do not come back). Start at 23.5 GiB, stop at 23.0.
- `light-turn.py` and `light-keeper.py`: while `quiet` lies there only stages in `light-turns/quiet-pass` go, one at a time, in turn 0, with the free disk in the log. `LIGHT_WIDTH` no longer passes `quiet`. `status` starts nothing. Both `--test` pass.
- 14:03 23,764 MiB, 14:05 23,816: below the start line. Measured cause of the last drop: a `relock` run at 14:02, about 260 MiB in three folders. The cause of the 7 GiB is still open.
- Types of the lane images and of the graph switch: no new error, 3 files judged each (logs of 13:4x read). The callers were not judged.
- `status` started the keeper in the older text; that is how it came back at 13:40.

## Results from 14:08 on (start 23.0 GiB, stop 22.5)

| What | Result |
|---|---|
| Sandbox joint run (14:15) | worker 25, behind-its-own 2, probe 17 green; sidecar ended by its memory limit (1,043 of 1,030 MB), no result, repeated alone with 2,048 |
| `💽️disk` on live (14:18) | 6 green, 2 red; the same two are red with our stages, both at a limit of 20 s: live's own |
| Types `the-handoff-keeps-its-predecessor` ae1253c6… (14:16) | no new error, 1 file judged |
| Types `an-idle-lane-lets-its-image-go` cb63180b… (14:08, run by lean-builds) | no new error, 3 files judged |
| Types `a-carried-job-takes-its-lane-with-it` a25831b3… (14:10, run by lean-builds) | no new error, 8 files judged |

The importers of these stages were not judged: they belong in the next joint check.

## 14:22 to 14:28

- The hub has room again (35.8 GiB at 14:21), the coordinating session took `quiet` away. `light-turn.py`: no ordinary run starts below 28 GiB by itself any more; a named one under `quiet` from 23.0.
- Sidecar test with our stages (2,048 MB): 8 green, 1 red (`facts.cache` undefined in the case of the scheduler role, line 86). This morning the same case was red too. Comparison on live queued first.
- `own-texts.py <stage>`: which receiver holds a text of its own that no journal ever carried; asked afresh, no answer is NOT KNOWN. First hit: g1-m08, `🛰️sidecar/👷️agent/🟦️.ts` (28 December), a file of sandbox step 2. Copy secured: `~/.local/share/semio/m08-own-sidecar-agent-2026-12-31.ts`. Decision with the coordinating session.
- The missing 7 GiB: very probably `.cache/b/birth-fcbc7a28…` (coordinating session, 14:06).
- Later, once there is room (coordinating session through change-sets): the renderer's test files nobody runs, 400 of 940 not on the renderer's own list. First only count, then groups of about 30, then a check that names a new test file without a list.

## Own texts on g1-m08 (all secured in `~/.local/share/semio/own-texts-secured/g1-m08`, the path beside each)

Standing yes of the coordinating session, 31 December, 14:45: a stage may land over a text when the ONLY own text is on g1-m08, is secured on the hub, and g1-m08 serves no jobs. The reason goes into `ownTextsReason`, the list to `worker-readiness`. Any other machine goes to the coordinating session.

| Text | File | Stage that lands over it |
|---|---|---|
| aab222c5… | `🛰️sidecar/👷️agent/🟦️.ts` | sandbox step 2; change-sets makes a stage from it |
| 76a8e37e… | `🚀️offload/🧪️tests/🌐️cluster/🟦️.ts` | sandbox step 3 |
| f9a8603c… | `🏊️pool/🧩️image/🟦️.ts` | idle lane; lean-builds reads it first |

Two places the standing yes does not cover, on any machine: `🚦️ready/🟦️.ts` (decides whether a machine is ready) and everything below `🔁️replica/` (decides whether a silent machine begins to send). There `worker-readiness` is asked first; `own-texts.py` stops until `ownTextsAskedWorkerReadiness` stands in the stage.json.

The cluster test 76a8e37e… and the admission file 3bd27b43… of g1-m08 are a pair (cost of a unit per kind of work), perhaps with `⏱️remote-cost/🟦️.ts` and two tests. `worker-readiness` looks at the set and offers it to `remote-exec`.

## 14:48 to 15:06

- Graph switch step 2 live 14:48:14 (would-promote alone, promotable 14:47:50). Sandbox step 2 live 14:56.
- Handed over 15:06 in one order: sandbox step 3, handoff, priority; one would-promote for the three, promotable 15:05:18.
- `a-lent-booking-names-its-memory` red (the capacity gate refuses memory booked per job); replaced by `a-lent-plan-names-its-booking` 7fce5f32….
- `an-opening-ends-with-its-watcher` red: 5 of 14 cases of its own new test, a lent machine gets no unit within 5 s; 88 neighbour cases green.
- Own texts: g1-m02 stands in the way of four stages (snapshot, pairs-driver, lent plan, play's joint job). Asked for a standing yes while its sync is off.
Superseded, never to be landed: one-carried-job-describes-many-components-step-1-stage and -step-2-stage (the policy asked for names of the same step). In their place: -first-stage and -second-stage.
Superseded as well: one-carried-job-describes-many-components-first-stage and -second-stage (text of 9ff1092a…). In their place: -landing-1-stage and -landing-2-stage (274b3d59…).
Superseded: an-idle-lane-lets-its-image-go-landing-1-stage and -landing-2-stage (the module loads a new table). In their place: -1-of-3, -2-of-3, -3-of-3.
