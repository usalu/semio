# 🌙️ Play as the idle load of the fleet (31 December 2026, 18:20)

Word of the user, 18:15, as passed on by the coordinating session: "The workers started working, keep on getting remote execution, remote cache ready, there wont be much headroom on the workers to build semio-tech play. The play website has low priority. Important are the mechanisms, so that when the workers idle again, it works blazlingly fast."

So: no play job as a fixed plan. Lowest rank, only on a Mac that is idle and that nobody else has work for; ends when own requests come; not started again on the same Mac at once; nothing on the hub.

## One piece = one component, and a stopped piece is not lost

- `play-idle-queue.jsonl`: 68 lines, one light component each, the next one always the one with the fewest new own crates, those with code not proven yet (acoustic, draw, sequence, stdio-mesh) at the end; 3,200 MB (brep 3,400), 20 minutes. Made by `light-groups.py 1` and `queue-lines.py`. The 15 heavy components are not in it.
- Seen on 31 December, 16:44 to 17:09: a job that was stopped after 25 minutes returned nothing, but 734 units were stored. The next try takes them from the cache (shown so far only with the small native job and glTF, not with play).
- So no slicing into library crates is needed. It would even be risky: Cargo joins the features of the packages named in ONE call, so a library built alone may get another key than inside a component (known of Cargo, not measured here).
- Floor per piece, when everything is cached: the restoring (614 units in 76 s on g1-m17), the component's own final step (50 to 85 s for four flow extensions, hub, 26 December) and the describing. So about three to four minutes (estimate).

## What still stands between this and "blazingly fast"

| Gap | Seen | Owner |
|---|---|---|
| Hub's store: at 14:41 half of what it dropped was younger than 94 minutes, bound 6.4 GB. **About 18:25: bound 40.3 GB, 11.2 GB held, nothing dropped for lack of room since 14:41** (remote-exec); full in about 12 h by its reckoning, follows the hub's free disk. Play needs about 7 to 11 GB (estimate) | | solved for now; watch |
| A machine's own store: unused entries go after 7 days, earlier when its disk is tight (rule read by remote-exec, not measured) | | |
| Restoring one unit at a time is slow: glTF, 602 crates in 3 min 51 s. Without `--parallelism=1` a job on g1-m17 ran up to ten units at once: 614 units in 76 s, 598 of them from the cache (remote-exec, before 18:18) | | solved by leaving the option out |
| Lowest rank: not in any queue. The first half, a standing lend (a Mac gets work as soon as it is idle), is being written as a stage; my 68 lines are noted as test load for the second half. Rest after a stop and another machine for the next try are on the same list | 18:25 | remote-exec |
| A wasm library without a measured peak is booked at 3,072 MB although four of five measured need about 1,590 | 17:51 | planner; the peak stage brings the numbers |
| The copy of the source took 63 minutes, nearly all of it waiting in line; the reading 11 to 15 | 15:30 to 16:33 | mine, see below |
| A changed SDK file makes every component compile again | | design, long run |

## What I do for the mechanism, without a machine

1. Refresh the source instead of laying it anew: `finish-source.py` did it in under two minutes at 16:59. Missing: files that came new on live.
2. The official release profile inside the source (`release-profile-in-source.ts`); proof by `play-policy-tiny` at an idle moment.
3. The measured peak in the report (`a-described-component-names-its-peak-stage`).
4. A piece that is done must not run again. Simple rule: it is done when its descriptor lies there for the SAME source digest. After any change of the source it runs again; the unit cache then restores what did not change, so that costs a few minutes and compiles only the difference.
   Tried and thrown away: a key per component over the files that can enter its build. In a small made-up source it was right, on the real one useless: 83,380 of 91,902 files lie in no crate folder, because the crates mount their sources from elsewhere, so nearly every change altered all 83 keys. An exact map would need the mounts of all 4,458 crates (rust-names.py) and their includes; not worth it for a few minutes per piece.
   How far a change reaches (own crates by number of components that contain them): 2,785 in one, 429 in 2 to 9, 639 in 10 to 39, 56 in 40 to 82, 541 in all 83.
5. `what-moved.py`: what live changed under the laid source, in 142 s at the lowest priority (91,902 files, 4,458 of 4,458 crates found). 18:20: 128 changed, 1 new, 3 gone, 10 manifests with other dependencies. Then it takes nothing and asks for a new reading.

Play's four first lines lie in `queue-g1-m21.play-aside.jsonl`, read by no queue.
