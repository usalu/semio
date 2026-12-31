# 🚦️ Limits for our jobs on the workers

One place for the limits, kept by remote-exec. Changes only on the word of the coordinating session.

## g1-m21: our own jobs, through `one-watched-job.py`, one at a time

| | Limit |
|---|---|
| Start, memory | the job's booking plus 256 MB, at least 1,536 MB; large checks such as the hub's 2,048 MB. Reported by change-sets at about 05:23 as the word of the coordinating session; confirmed by it at about 05:30 |
| Start, other | 20 GiB of free disk, memory calm, nobody waiting there, no other job of ours |
| Stop | disk below 12 GiB; memory not calm in three readings; records older than five minutes; a request of the machine's own (not lent) waiting for two minutes |
| Order | given by remote-exec; closed since 05:25:58 (32 images attached). When it takes jobs again: glTF, change-sets, hub apps, plugin build, hub check |

## g1-m17: single jobs past its mark, through `first-free.py`

- Order at 05:58, word of the coordinating session: gate run of change-sets, then live-is-whole's block (glTF's editor, lock samples dag and flow, renderer, eight hub apps), then lean-builds' plugin crates, then one single unit of remote-exec.
- Start from 3,000 MB grantable (lean-builds' plugin build: 3,072), source sent beforehand, mark off for 45 s at most.
- For live-is-whole's block (word of the coordinating session, 06:20): no job below 29 GiB of free disk.
- Disk: 36.3 GiB at 04:45, 30.8 at 06:12. No lane has an image there, all are plain folders below `.cache/b/r/m/u/l`.
- Free disk is written down before and after every job. When three jobs together leave more than 2 GiB there: stop and tell the coordinating session (its word, 06:25).

| Job | Disk before | Disk after |
|---|---|---|
| change-sets, broken set, 294f5032, 06:18 to 06:20 | 30.8 GiB (06:12) | 31.2 GiB |
| live-is-whole, glTF's editor, 06:27 to 06:33, green, Cargo 5 min 34 s | 31.2 GiB (06:26:37) | 30.2 GiB (06:33:10, the same at 13:30) |

- What grew there between 06:12 and 13:34, by the machine's own count, which is partial: `.cache/b/r` 8.81 to 9.56 GiB, `r.orphaned` 14.8 to 16.0 GiB. In `r` five debug lanes hold the same crate with 54 MB each; whether they are lanes of our finished jobs is not known. Snapshot before the renderer: `rce-logs/20261231/m17-partitions-before-renderer.json`.
- **Answered by lean-builds (13:42): every carried job leaves its whole lane behind**, because the native removal always meets the lane's own `lane.ledger` and gives up without a word. So each job costs its lane's size for good, until the native front is mended (release and approval of the user needed). glTF's lane was p69dff.
- **g1-m17 takes no job of ours since 13:37**: "not serving until promoted". Its own unsent `describe/emitter` text asks for two exports the current `release-handoff` no longer has. With worker-readiness.
- **No carried job anywhere while the hub is below 27.8 GiB**: its content store refuses uploads (HTTP 507, seen by live-is-whole at 13:35).
- `one-job-past-a-mark.py` now has the limits of 29 GiB (g1-m17) and 26 GiB (g1-m10) built in, for the start and during the job; before it stopped only below 12.
- Order (13:36): renderer (word given), play's smallest wasm component, then eight hub apps, process3d, one lock probe.
- Stop: disk below 30 GiB, memory not calm, a request of the machine's own waiting for two minutes. 1,545 unsent files: no restart, reset or clean-up.

## g1-m10: single jobs past its mark (word of the coordinating session, 13:50)

- Until the priority stage is live and proven: only tiny jobs, at most five minutes, ended at the first own request, never below 26 GiB (`one-job-past-a-mark.py g1-m10 <log> --own-wait=0 --most=300 -- …`). Now: play's `semio-wasm-return`, two runs, once the hub is above 28 GiB.
- **First carried wasm build that came back** (play, `semio-wasm-return`, 2 crates): 14:24:47 to 14:25:04, exit 0, `semio_wasm_return.wasm` with 14,384 bytes and `cargo.log`; disk 32.81 GiB before and after; mark back at 14:25:00. The hub had about 34 GiB free; at 23 GiB my job of 13:38 had hung on its hand-in, which fits the cause I read in the code.
- Afterwards: renderer, eight hub apps, process3d, one lock probe, the plugin build, one at a time.

## Open for compile units of others (closed until our work runs behind the machine's own)

| | g1-m10 | g1-m18 |
|---|---|---|
| Disk | 26 GiB | 12 GiB |
| Two sync rounds in a row | 90 s | 200 s |
| Swap | 3 GB | 6 GB |
| Own requests waiting | 5 minutes | - |
| Both | memory danger for 60 s; attestation older than 5 minutes; sandbox not `full`; backlog above 1,000 and not smaller after five minutes; `dependencies` failing; partition `d` without its image |
| Opens again | with proof that a unit ran at nice 10 | the same, and: under 300 incoming, rounds under 120 s, processor under 80 % over 15 minutes |

## What lent work leaves on a disk (31 December, from the watchers' logs)

| Window | Units taken | Free disk | Per 100 units | Beside it |
|---|---|---|---|---|
| g1-m07, 15:50 to 16:05 | 155 | 22.8 to 22.5 GiB | 0.2 GiB | no build of its own |
| g1-m10, 15:17 to 15:33 | 116 | 32.0 to 31.0 GiB | 0.9 GiB | none seen |
| g1-m07, 16:05 to 16:26 | 136 | 22.5 to 18.3 GiB | not usable | its own build began |
| g1-m10, 16:37 to 16:42 | 17 | 29.1 to 23.7 GiB | not usable | fell on after the lend had ended; not from the units |

- What stays of a unit are its inputs, in the worker's blob cache (`RemoteExecutionBlobCacheV1`): bounded, least recently used go first, and it also shrinks when the machine has less free disk than the reserve. So it fills once and then stays.
- What is not bounded yet: the lane of each carried job (2 to 3 GiB for glTF by the disk before and after), until `a-carried-job-takes-its-lane-with-it` is live.

## 17:40: g1-m22 and g1-m17 are lent (word of the main session, 17:34)

- Both end at 26 GiB free. Both hold unsent work: nothing is restarted or cleaned up there.
- "Receives only" is not published by any record. Watched instead: the start time of the sync process and the machine's own log of sent changes (`head.json`: segment, events, clock). On both machines that log has stood still since before their sync started, so they have sent nothing since. Noted at 17:40: g1-m22 (2, 413, sync 1798507771169), g1-m17 (47, 2491, sync 1798222980050). The start time is compared every two seconds, the log every minute; a change ends the lend, and it does not open again by itself (`stay-lent.sh`).
- Priority proofs now outlive a restart of the agent while the priority module and its uses in the worker keep the same sum (`open-next.py`, `priority-way.json`; unchanged since 15:07:38). Compared is the hub's text, not the worker's. g1-m17 and g1-m22 needed a fresh one for agents started before 18:00; both green at 17:40.
- `stay-lent.sh` runs for g1-m18, g1-m07, g1-m22, g1-m17 until about 07:30.

## 19:21: g1-m08 stays marked until the second block is taken over THERE (word of the main session, 19:22)

Fence 2 replaces the worker of the remote operation on g1-m08 before its `📦️artifacts` program follows. In between a carried Wasm build would fail at its end over there. So: the mark is not lifted and the machine is not lent before `a-wasm-build-names-what-is-missing-stage` is live and running on g1-m08 itself. It stands in the reason of the mark, too.

## 20:19: no carried test without the fence, on any machine (word of the main session, 20:17)

- `with-pass.py` gives a pass for `--action=test` only when `fenced-there.py <machine>` says yes: the fence is live on the hub, the machine has exactly the same eight files on its disk (its own signed read), and its agent runs what lies on its disk. Every machine is marked, so no carried test gets in without such a pass.
- Both files are needed: a new worker with an old `carried-source` would run a test without the fence and still say "fenced".
- Checks and builds are not concerned: the fence is opened only for `--action=test`.
- g1-m21: the reason stands in its mark, until 3 January 20:19. The test of lean-builds that waited there was taken out.
