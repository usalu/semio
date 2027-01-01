# The gathered landing of the tools' code (1 January 2027), for the coordinating session's reading

**SINCE 11:53 WITHOUT THE LIST TOOL** (coordinating session: its question reads every journal of every Mac from time 0, 387 MB, for each workspace in each command; live-is-whole mends it). What lands is the door role and waiting outside alone.

Joint text: `~/.local/share/semio/door-and-outside-CHECK-ONLY-stage/tree`, 2831a660aae544039508fb60fce2133c05a26eddfea662d0ba3c2be4c7fd54e8, 23 files: a-restart-is-supervised-through-the-door-role (589c49853bb9f976…, 7 files) and a-waiting-command-waits-outside (72b39ad0b5eb7196…, 17).

## How it lands

| step | stage | sum | files |
|---|---|---|---|
| 1 | `door-and-outside-step-1-stage` | a3c10158ab8a4394b1823797601aff73ba93537d0982123cb29094b82b64fcc7 | 9 new ones, nothing on live asks for them yet |
| 2 | `door-and-outside-step-2-stage` | 6a59b2ce8673dd2587b831396bc2083cf5d6d988f24f447f66e22a81acae5279 | 14 changed ones; cannot land before step 1 |

Way back: `door-and-outside-way-back-1-stage` 32597f1f516463c745ddea7274377d2401c0670e70229e1ab59684f8b333595b (14 old texts), then `-2-stage` c4f1c351d8369bc947f3b0b9f1fb39669222ec02f112dc4c264a555ca953d9d6 (the 9 away). Tried in a copy, on the files only: no import leads nowhere after any step, today's text in all 23 at the end; lean-builds had worked out the same sums. At once, for one machine or command, without a landing: `SEMIO_HOST_QUEUE_OUTSIDE=off` (waiting outside only).

## What it does

1. **A command that waits for memory waits outside.** After the declared time its programs end, and a small program keeps its place in the queue. Once there is room, the command runs below the same process with the grant that was waited for.
2. **A restart is supervised through the door.** The process between supervisor and worker names itself, so a worker answers to the supervisor and does not stay loaded.
3. **A grant taken over after a restart stays alive.** Today it keeps the start time of the process before and reads as a dead one's.

## The files, one line each (paths below `🔨️modules/`)

### Waiting outside and the door (step 1: new)
| file | what it is |
|---|---|
| `🎫️gate/🚶️outside/🔣️.json` | the policy: time until a command leaves, which commands may, variables, texts |
| `🎫️gate/🚶️outside/🟦️.ts` | the rule when a request leaves, and its ticket |
| `🎫️gate/🚶️outside/🧬️schema/🔣️.json` | schema of policy and ticket |
| `🎫️gate/🚶️outside/🧪️tests/🔣️.json`, `🟦️.ts` | cases and their test, also by a third-party validator |
| `🚪️door/🚶️outside/📜️script.ts` | the small program that waits; SIGINT 130, SIGTERM 143 |
| `🚪️door/🚶️outside/🟦️.ts` | the door replaces itself with it and watches the grant it comes back with |
| `🚪️door/🚶️outside/🧪️tests/🟦️.ts` | the same across real processes, both signals |
| `🤝️supervision/🧪️tests/relay.json` | cases for the process between supervisor and worker |

### Waiting outside and the door (step 2: changed)
| file | lines | what changes |
|---|---|---|
| `🎫️gate/🟦️.ts` | +20 −3 | a request may leave the queue; whose grant an offered one is |
| `🎫️gate/🤝️handover/🟦️.ts` | +3 −3 | a grant taken over carries the start time of the process that holds it now |
| `🏗️build/🌡️host-capacity/🟦️.ts` | +2 −1 | takes the grant it waited for outside, if it is its own |
| `🏛️sealed/🚦️trampoline/🟦️.ts` | +10 −7 | settles an offered grant; loads the new module only when a start carries a ticket or an offer |
| `🏛️sealed/🚪️entry/🚀️kernel/🟦️.ts` | +3 −2 | hands the supervision on to the kernel |
| `🚪️door/🔄️restart/🟦️.ts` | +6 −2 | offers waiting outside for outermost, supervised commands that are no services |
| `🔄️reexec/🟨️.mjs` | +9 −2 | a ticket becomes a request for a replacement |
| `🤝️supervision/🟨️.mjs`, `🟨️.d.mts` | +10 −2, +5 −1 | names the process in between, and accepts it |
| tests: `🤝️supervision/🧪️tests`, `🛡️resilience` | +31 −4, +1 −1 | cases for the above |
| tests: `🚪️root-command`, `🚪️door/🧪️tests`, `🚦️trampoline` | +16 −14, +10 −4, +65 −62 | folders of their own instead of the person's real ones |

## Results

| check | result for the 23 files |
|---|---|
| tests, official | GREEN, 11:59: 15 of 15 files |
| types | running since 11:59 |
| would-promote | after the types |
| the three mended files with live's program text | green, by lean-builds in its copy, 11:14 to 11:18: 21, 16 and 33 cases |
| before, with the list tool beside them (33 files) | types green 11:47, promotable 11:50, 18 of 18 files green 11:43 |

`copy-still-live.py` was mended at 11:45 while this landing waited for it: what lies beside a test that is only reached by name does not void a run any more. 235 test folders drop out, none in the tools' own code.

## What nobody has tried

- The sealed door itself with a command that waits. lean-builds does it at once after the landing (`real-call.py`), I do a real `repo stage test` and `repo land` check, and on one running Mac a Cargo check and `doctor`.
- Both steps of the way back with programs running.

## Own, unsent texts on Macs that are off (all secured, all read)

g1-m02 (host-capacity, gate), g1-m08 (host-capacity, gate, trampoline). Nothing of them has to go in. One place collides, g1-m08's trampoline. Merged texts for g1-m02 lie in lean-builds' ticket, `for-g1-m02/`, not tried.

## Starts anew with step 2

Tools and agents on each running Mac once, about three minutes each (worker-readiness). The sync does not.
