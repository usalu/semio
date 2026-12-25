# 🧭️ Coordinator, 24 December (evening)

## Measured

| | 16:12 | 18:11 |
|---|---|---|
| remote units running / queued | 4 / 4 | 4 / 24 |
| cores free of total | 102.2 / 172 | 88.6 / 182 |
| workers ready | not sampled the same way | 10 |
| landed | 0 | 0 |

No gain in throughput up to 18:11.

## Why the hub was stuck (18:14)

1. The cache server (pid 12520, since 13:59) had a 6 GB footprint, nearly all JavaScript heap; its governor passed the soft bound 11 times without getting below it.
2. `nfsd` used about 75 % of a core and the replica daemon about 74 %; a `repo show projects` graph refresh of the graph role held memory for over 40 minutes (398 of 5876 projects).
3. A cargo request of 8192 MB (fleet-native, a check of live code known not to compile) held all spare memory at the head of the queue for 35 minutes; the landing batch and the crate checks waited behind it.

## Done

- 18:16 cache server restarted with SIGTERM to that one process. Served again at 18:18: a gap of 94 s, some uploads in flight aborted, no 401 in the log up to 18:18. Footprint after two minutes 1.3 GB (resident). The cause of the growth is open: fleet-recovery.
- Next work sent to all five lanes.

## Needs the user

- Release of the hold `native` (macOS grant): m02, m15, m17, m22 are held by it, and m14, m16, m18, m20 cannot retry their native stage.
- m05: restart the mesh on the machine. m12: workspace repair on the machine.
- Unpublished work on m03, m04, m06, m13; who switched sync off on m10.

## 18:25, blocker g1-server-1380 (cache health 503)

- Two fleet runs were refused at 18:19 and 18:20, one to two minutes after the cache restart. Not reproducible at 18:25. The server log shows no 503 after the restart, so the answer probably came from the client side; the cause is not established.
- The rerun showed a second fault: `--on=any` asked only g1-m13, which has no execution worker, and ended with exit 2 without the unpinned attempt. Scheduler log since 15:54 CET: 23 such declines each for m03, m10, m13. Owner: fleet-slots.
- Refusals in the same log section: 504 `memory`, 134 `queue-order`, 83 `not-ready`, 37 `replica-behind`. Memory on the workers remains the main limit.

## 19:25, new files held back on a worker

- 19:07 to 19:17 the root Cargo workspace did not load on the hub: `Cargo.toml` from g1-m22 listed a package whose files never arrived. fleet-crates placed the three originals; `cargo metadata --locked --offline --no-deps` passes at 19:18.
- Search for further held files: fleet-recovery. `held-puts-publication-stage` (makes the hold visible): fleet-landings, next batch. Permanent fix: next binary, with the user.
- First batch (ten stages) refused at 18:40 on a missing type declaration, nothing applied; second run in progress.
- Cache server: 1.7 GB resident after 67 minutes.

## 20:15, held files are a fleet-wide fault

- 19:15 to about 20:03 every `repo cargo` and the remote path were blocked on the hub (g1-server-1382): an edit from g1-m01 imported `🧭️replica/🗃️census`, which had not arrived. Placed from m01 with checksums; `repo cargo` metadata exit 0, module test 6/6.
- Scan of today's edits: 92 missing import targets including false hits (`missing-imports-2026-12-24.jsonl`, `missing-imports-scan.py`). Origins: m01 26, hub 15, m17 14, m02 12, m07 9, m22 6, m15 5, m11 4, m20 1.
- Also placed from m01: `🧹️cache-gc/📦️dependency-store` (test not run). The rest: fleet-recovery.
- `✏️s/🔌️plugins/🪺️nest` belongs to the same fault (m01).

## 20:20, first landing: batch 2, seven stages

`registry-keeps-keys`, `narrow-recheck`, `resident-charge`, `mcp-level`, `growth-kill-records`, `growth-sidecar-path`, `births-census`. Rollback ids: `result-landings-2026-12-24.md` and `batch2.log`. Checked by comparing every stage file with live at 20:21: all identical, except one file of `resident-charge` that `mcp-level` (stacked on it) changed further; live equals the later one.
Cache server answers after the landing, 3.1 GB resident after 124 minutes.
Workers at 20:21: m15 ready again; m20's readiness loop stopped (daemon exits with 130); m16 and m18 fail to promote; m21 now `stage-held`.
Batch 3 (from 20:20): `bundle-b`, `health-rest`, `agent-mesh-receiver`, `over-grant-stop`, `cargo-check-floor`, `hold-per-server`, `landing-speed`, `batch-blame`.

## 21:05, root cause: the hub published nothing from 10:03 to 20:56

- Found from the slots lane's note that only m07, m11 and m15 serve. m16, m21 and m22 held the edit that imports `🧭️replica/🗃️census` without the module; none of the four workers read (m15, m16, m21, m22) had the files landed at 20:20.
- The hub's own journal ended at 08:59. Daemon log at its start (10:03 CET): "This binary is not a sealed one of the store …: the daemon only receives and publishes nothing." The binary `b39454b6…` is sealed in the store (`native/darwin-aarch64/001797772901648-b39454b64376090b`, 21 December). The running version looks for the seal only at start (known as g1-server-1360 for m06 and m13); the live source looks again.
- Before the change: 14 of 5186 files that workers changed since the hub's start differed on the hub; hub versions saved in `~/.local/share/semio/hub-before-publish-2026-12-24`.
- 20:53 `repo fleet mesh call g1-server restart-replica`; started again 20:56 without the warning; cache kept serving. 3236 hub events by 21:05, census module among them.
- Not yet shown: that the workers recover. At 21:05 m01 and m11 serve, m07, m21 are promoting, m02, m15, m16, m17, m18, m22 fail.
- Consequence: everything written on the hub today (lock files, repairs, batch 2) was not on any worker before 20:56. "Landed" in the sections above means the hub only.

## 21:42, workers come back

| | 20:41 | 21:42 |
|---|---|---|
| serving | m07, m11, m15 | m01, m02, m16, m20, m21, m22 |
| promotion fails | m02 (promoting), m14, m16, m17, m18, m21, m22 | m07, m11, m15, m17, m18 |

(m14 has published no newer record; m01 was not in the 20:41 list.)
- After the restart the hub had sent 15 of the 58 files of batch 2; files changed before a restart wait for the full scan (one 50 ms slice per loop turn of 3 to 50 s). Refreshing the timestamps of the unsent files sent them: 58 of 58 at 21:38.
- 21:11 g1-m17 put back the old versions of three landed host-capacity files; restored at about 21:36 from the landed stages. No other hub change was reverted by a worker (journals since 20:50).
- Of the files changed on the hub since 10:03 (without generated folders and files over 5 MB) 5036 were sent at 21:35; 34 more released; 6 have a newer worker version and are left to fleet-recovery.
- GitKraken on the hub (`git add --intent-to-add` every 70 s) restarts the hub's check of the 9.2 GB git pack each time.

## 22:27, arrival of batch 2 and first effect

- All 58 files compared by sha256 at 21:56 to 22:03: complete on m02, m07, m11, m16, m18, m21, m22; m17 19, m15 0. m20 and m01 were not read before the time limit. m01's cursor had not passed the hub's old journal end at 22:23, so it has none of tonight's hub changes.
- Serving since 21:53: m01, m02, m07, m11, m16, m18, m20, m21, m22. Not serving: m15, m17.
- Samples: 27 before 20:56 against 4 from 21:50: running 3.6 → 5.5, queued 14.5 → 6.5, free cores 82.9 → 70.7. Four samples are few; one value of the evening before the fix was 10 running.
- m15, m17 and m01 take 3 to 10 minutes per sync turn, nearly all in the publish step. 87 held files placed on the hub at 22:19 (`placed-held-files-2026-12-24.jsonl`) did not shorten the turns, so held files are not the cause. Diagnosis: fleet-native.
- m02 attests `unsealed` and publishes nothing: fleet-recovery.
- Refusals in the last 3000 scheduler log lines: 682 `memory`, 143 `queue-order`, 87 `replica-behind`, 72 `not-ready`.
- Sampler: 36 samples complete; second run (60 samples) in `fleet-samples-2026-12-24-night.jsonl`.

## 22:35, why m17 undid three landed files

- fleet-recovery (inferred from log and journal, not reproduced): m17's replica read the files before the hub's change of 20:59 arrived and published them at 21:11 after a 19-minute slice, with the hub's new content as base. Slow machines (m01, m15, m17) can do this to any landing. Engine test and fix for the next binary: fleet-native.
- `revert-watch.py` runs in the background for 12 hours; it finds the three puts of 21:11 and none in the 30 minutes before 22:32.
- 22:30: m20 58 of 58 files of batch 2, m17 19, m01 0.
- Six files with a newer worker version: fleet-recovery merged four by hand, two already held the worker's edit; its tests are running.

## 25 December 00:10

- All eleven workers with a current serving record serve: m01, m02, m07, m11, m15, m16, m17, m18, m20, m21, m22 (20:41: three). m01, m14, m18 still have 1500 to 2000 changes to apply, m15 and m17 about 210.
- fleet-crates reported a hub edit undone at 23:15. The hub's guard log names five files since 20:56: two huffman files and three generated index files. The repair had restored content of 16 December, which the guard takes for an old echo. Both files were sent as the current version at 00:08. Engine test: fleet-native.
- The 58 files of batch 2 are unchanged on the hub, the three restored ones included; no new revert by a worker.
- Remote units running 0 to 8, queued 5 to 7 in the last four samples: no clear rise. Batch 3 is still in its test gate.

## 25 December 00:41, batch 3 and the cargo proof

- 00:26 landed: `over-grant-stop`, `cargo-check-floor`, `hold-per-server`, `batch-blame` (34 files). 00:28 to 00:31 all 34 on m02, m07, m11, m16, m20, m21, m22 (sha256); none on m15 and m17.
- Cargo check of `✏️s/🔌️plugins/🀄️wfc`: no verdict. m21 does not offer `cargo`, m22 `stage-held`, m16 `queue-timeout`, `any` waited 6.5 min until my time limit. The done condition of the slots lane is still not met.
- Bottleneck now: workers that offer `cargo`. Fully ready: m15 only. Workspace stage fails on m07 (disk image held), m11 (deadline), m21 (cause unread); native faults on m16 (disk) and m18 (old compile fault); `stage-held` on m02, m17, m22. Assigned to fleet-recovery.

## 25 December 03:56, proof and finishing mode

- **Cargo check on a 16 GB worker passed:** `wfc` on g1-m02, exit 0, 2569 s, run `20261225T015801872Z-20196-0x7u5j` (`--on=any --memory=2560 --seconds=3600`). m02 is `stage-held`, so the `native` hold does not block cargo there; my table of 00:41 was wrong on that point.
- Live since 00:26: `retirement-device` (02:54), `stage-compute-3` (Rust, 03:13). Batch 4 and rust-batch5 are in their gates.

| samples | n | running (max) | queued | cores in use | free |
|---|---|---|---|---|---|
| 24 Dec 16:15 to 20:56 | 27 | 3.6 (10) | 14.5 | 95.1 | 82.9 |
| 24 Dec 21:50 to 25 Dec 00:26 | 16 | 5.2 (9) | 7.3 | 100.2 | 79.9 |
| 25 Dec 00:26 to 03:55 | 21 | 7.1 (14) | 10.2 | 86.4 | 86.3 |

Running remote units have about doubled. Cores in use have not risen, so the fleet is not saturated.
- Serving at 03:55: ten workers; m22 not.
- Weekly usage of the account 95 %, reset 26 December 06:00 UTC. All five sessions were told to write handovers and stop; the landing session finishes batch 4 first.
- **Where to go on:** 1. result of batch 4 and rust-batch5; 2. workspace stage on m07, m11, m21; 3. data-safety finding on mass deletes (result-native); 4. next binary with the user.
