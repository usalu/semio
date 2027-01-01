# 🌙️ Play as the idle load of the fleet (31 December 2026, 18:20)

## 22:36: play goes ahead again

Word of the user, about 22:30, as passed on by the coordinating session: "All workers also have plenty of space and they just have a lot of leftovers. Most of the workers are idle and are free again to contribute to distributed semio-tech play build." The Macs' own people stay first. The sections below are from 18:20; where they say that nothing starts, this one replaces them.

- **Source:** `play-whole-folder`, frozen at 17:00:53. It holds none of the names that make `semio-plugin` red on live since then. `play-first-1` began 498 of the 572 own crates of stdio-media from it without an error line. Not shown yet: the other 74, among them `semio-plugin`.
- **Second ground for this source:** `whole-12-renderer-folder`, from which `semio-plugin` really compiled (checked for the Mac, not for wasm), shares 13,945 files with it; 13,940 are the same, and none of the five others belongs to `semio-plugin` (22:37).
- **Shown at 23:02:** stdio-media compiled for wasm from this source on g1-m22, `semio-plugin` included: 12 min 58 s, no error, about 3.0 GiB of disk with everything. It did not come back, because the second half of the job failed (next point).
- **The describing tool is a second build:** `semio-plugin-describe` runs on the Mac itself, so about 430 crates compile again for the Mac. Its last step is booked at 4,096 MB; the grant of 3,200 could not grow, because the growth program on g1-m22 ends with `InvalidData`. The job was ended at 23:27.
- **First component finished, 23:48:13:** stdio-media with its descriptor (`play-describe-first@m22.1-out`), channel 29, accepted by `descriptors-to-stage.py --check`. Wasm part 12 min 41 s, describing tool 3 min 13 s, 1,270 units restored, 124 compiled, 4,100 MB.
- **Pieces since 23:49:** `play-pieces.jsonl`, written by `pool-pieces.py`. `play-group-…` (35, only g1-m22, 4,300 MB): up to four components of one workspace with describing. `play-try-…` (only g1-m02, m07, m10, m18, 3,200 MB): one component without describing, to find compile errors and peaks early. The describing tool hangs on the macro chain too, so until that repair is live its last step (booked at 4,096 MB) is built anew in every describing job; only g1-m22 can grant that.
- **Spreading:** by the common pool of `remote-exec` (`pool-worker.py`). `feed-pool.py` (10 tests), started by `start-feeder.sh 2`, keeps at most two untaken lines per choice of machines; a compile error closes every piece that needs the broken crate; a piece cut without a compile error enters again, three times at most.
- **The macro repair is live (00:13:58) and proven (00:41):** `a-macro-holds-no-lane-path-stage`, lean-builds. stdio-media on g1-m10: before 787 s, 118 units compiled, 108 crates missed before the last one, that one reached after 499 s; after, in a second new lane: 410 s, 10 compiled, 797 from the shared cache, 0 missed, 128 s. On g1-m07, which had never built it: 0 missed, 133 s. New name of the cache program: `rustc-wrapper-be904f39e2ccf870` (g1-m07, g1-m10); g1-m22 has a text of its own (`452f0bc5bc377e8d`).
- **Broad run since 00:42:** `play-one-…`, 65 single light components without describing on g1-m07, g1-m10 and g1-m02 (once it has 12 GiB), 3,200 MB, room 2, rank 7, fed by `start-feeder.sh 4`. The groups of four and eight are given up: they only made sense because of the chain.
- **Sources (1 January, 02:17):** `play-whole-folder` is frozen, digest `b86da729…900be`. By hand in it: the crate `semio-hub-stdio-catalog-projection` declared in three PDF manifests, `semio-plugin-store-lifecycle` in acoustic's, `native_source` taken out of an XLSX re-export; old files in `play-whole-folder.before-fix`. `play-december-xlsx-folder` is a copy with the WHOLE XLSX folder of commit 50d29c53c11 (27 December 2026, 04:35), made by `xlsx-of-december-27.py`, because live holds half of g1-m11's unsent XLSX work. Only ten components use it: vcs (trial), sequence, fem, demonstrator, norm-energy, -product-data, -eurocode, -eurocode-ground, -materials, -structural. In every table they carry "XLSX as of 27 December". The coordinating session allowed this way and forbade g1-m11's unsent files.
- **Describing:** `play-proof-4` builds stdio-media with the describing tool on g1-m22 (4,100 MB). If the tool then comes from the cache, the other Macs can describe with 3,200 MB; otherwise the descriptors stay with g1-m22.
- **What defeats the cache (23:42):** the same component, same source, same Mac, built twice: 111 units missed, then 109 again. The chain always begins at `wit_bindgen_rust_macro`, which holds the path of its build lane; `semio-plugin` and about 100 crates behind it follow. Blocker g1-m15-454, confirmed; repair asked of `lean-builds`. `cache-roots.py` finds the beginning of such a chain in a job's output.
- **Memory of a "light" component (23:58):** once g1-m22 had built it, it books the crate `semio_hub_stdio_media` with 3,834 MB (learned; about 3,330 without the margin of 1.15, computed). At 3,200 MB the third job was ended there after 566 s, since a grant cannot grow. So: 4,300 on g1-m22; elsewhere 3,200 passes only until a Mac has built the crate itself.
- **Tiny job:** twice green on g1-m02 (10 s and 5 s), `.wasm` byte for byte the same. Not shown: that nothing was compiled in the second run (the counter of the whole Mac says 2), and the way from Mac to Mac.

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
