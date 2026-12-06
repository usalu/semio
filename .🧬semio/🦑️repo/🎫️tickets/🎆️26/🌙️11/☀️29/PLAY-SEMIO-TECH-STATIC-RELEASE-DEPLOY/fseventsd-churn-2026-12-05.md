# fseventsd churn on the Data volume (2026-12-05)

Read-only design pass: file reads, `ps`, `mount`, `df`, `vm_stat`, `ls`, `find` only. Nothing was run through `repo`, bun, cargo or git. Aligned with the leak ticket `🌙️12/☀️04/ELIMINATE-MEMORY-LEAKS-ON-COORDINATOR-AND-WORKER-MACHINES` (`watch-policy-change.md`, `summary.md`, `replica-supervisor-leak.md` section 5), which owns fseventsd attribution, and with `snapshot-churn-2026-12-04.md` (this folder). Neither is repeated here.

## 1. Facts on this host (measured now)

- `fseventsd`: pid up 4 d 3 h, RSS 4.99-5.2 GB, VSZ 495 GB. Minutes earlier `ps` showed 0.45 GB for the same process. RSS swings by 4 GB within minutes because the compressor holds the pages (570k pages in the compressor, 9k free, 153 M swap-ins). RSS is therefore not the right gauge on this 16 GB host; use `footprint` (section 6).
- The leak ticket's own series fits "writer-driven", not "client-leak": 6 MB flat for 9 h after the 12-04 restart while the repo's FSEvents clients were bounded, then 3-5 GB oscillating at 100-145 % CPU while agent sessions copied whole trees (`cp -cR` into `~/.l/...`, overlay copies, staging chains). The level follows the copy workload.
- Already silent (`.fseventsd/no_log` plus `.metadata_never_index`): every `.cache/b/*/m` image (l, t, d, g, o, p, r, n and the nested native images). Images are sparse (`t` 8 GiB cap, 3.1 GB allocated; `r` 96 GiB cap, 16 GB allocated), so a new image costs only what it holds.
- Still logged (Data volume `disk3s5`): the checkout, `~/.l/3f08` (9 lane trees of ~182k files each, `s`, `sn`, `sp`, `sr`), 8 stage overlays `~/.l/3f08/st-agent-*`, `~/.l/.snapshot-leases`, `.cache/scratch`, `.cache/f`, `.cache/b/c` (sqlite), `.cache/test-sandbox`, `/tmp/st*`, `/tmp/sg`, `$TMPDIR` (`/var/folders/...`).
- No `~/.lv` volume exists on this host (the leak ticket saw one on the coordinator). The framework has an unused module for exactly this: `🔨️modules/🏃️process/🏗️build/🤫️hot-volume` (`decideHotVolumeV1`, `ensureHotVolumeSilenceV1`, `hotVolumeProvisionPlanV1`, 128 GiB sparse `hot.dmg`). Its only importer is its own test, so nothing calls it.
- Cargo targets and bun caches already live on images (lane `t`, `r`, `p`). No `target` directory was found at the checkout root or one level below (shallow check only).
- Git fsmonitor: one daemon, 3 MB. Snapshot leases: 571 sqlite files, 4 touched per minute.

## 2. Per-writer attribution (estimates, not measured per client)

Events are FSEvents per path (file-event flags). A clonefile costs about 2-3 events (create, inode meta, xattr), a delete 1. The measured lane clone (182,478 files in 135 s) is about 1.3k files/s, so 2-4k events/s for two minutes.

| # | Writer (code) | Where | Estimate per occurrence | Frequency | Share |
|---|---|---|---|---|---|
| 1 | Agent and script tree copies (`cp -cR` of plugin trees, overlay or staging copies; not repo code) | `~/.l/...`, `~/semio-wave-*` | 10^5-10^6 | continuous under agent load | known dominant by the leak ticket's 12-04 sample (100-145 % CPU) |
| 2 | Lane lifecycle: new lane donor clone, `pin-invalid`, `directory-missing`, retirement (`snapshotPruneV1`, 24 h age, cap 8) | `~/.l/3f08/s/*` | 0.4-0.7 M per full create plus delete | 0-9 per day (1 of 44 changelog rows was `full`; the history-expired path now reconciles) | high but bursty, 0.5-2 M/day typical, ~6 M/day worst case |
| 3 | Test sandboxes: `createTestSandboxV1` under `/tmp/st/<session>/<id>`, `/tmp/sg` private repos, `mkdtemp(tmpdir())` in 1,014 test files (1,728 `mkdtempSync` test files in all) | Data volume | 10^2-10^3 per test file (git init and sqlite are the heavy ones) | a full suite is 10^5-10^6; bursty | high, second largest repo-owned writer |
| 4 | Stage overlays (`stageSyncTreeV1`, `landUpdateTreeV1`, `landBuildOverlayV1`) | `~/.l/3f08/st-agent-*` | warm: staged paths only (10^1-10^2); cold or forced walk: the cloned roots | per `repo stage` or `repo land` run; 8 overlays, sync seq 1808 | low warm, high on cold. `retain: true` keeps them warm |
| 5 | Lane refresh per command | lane trees | 65-203 copied + 2-8 removed, about 200-600 events | ~100 generations per day | negligible (<0.1 M/day) |
| 6 | Replica applying peer writes (temp, rename, modify) plus `.git` index and objects | checkout | 3 events per replicated file | edits of 50+ machines, 10^3-10^4 per day | low (10^4-10^5/day) |
| 7 | `.cache/scratch` (TMPDIR of repo children), `.cache/f`, `.cache/b/c` sqlite WAL, snapshot leases | `.cache`, `~/.l/.snapshot-leases` | 1-10 | leases 4 per minute | negligible |
| 8 | Cargo, bun, nx, native builds | image volumes | silent (`no_log`) | high | 0 logged |

Mechanism caveat: fseventsd memory is (a) its in-memory event store per volume, which grows with distinct paths touched per flush window, and (b) per-client queues of consumers that fall behind. Under this host's memory pressure, slow consumers (bun at 0.67 GB, the compressed Claude helpers) make (b) worse, a feedback loop. Neither is separated by evidence yet.

### Missing attribution evidence
1. Events per path prefix and per second, idle versus under a test suite versus under an agent copy (row 1 versus 2 versus 3 ranking rests on code reading and the 12-04 sample only).
2. fseventsd memory split: store versus client queues versus number of streams. Needs root.
3. The number and identity of live FSEvents clients (mds, backupd, replica, resident change journal with `backend fsevents`/`trust exact`, native-build volume witness, git fsmonitor, Claude app, editors).
4. Whether Spotlight and Time Machine consume the Data log heavily (they are clients and do not appear in repo code).

## 3. Ranked options

Hard constraint 1 applies throughout: a clone cannot cross volumes. Lane trees and stage overlays are clonefile clones of the checkout, so they must stay on the checkout's volume.

| Rank | Option | Removes | Cost and risk |
|---|---|---|---|
| 0 | Measure first (section 6): 60 s census windows idle, during a suite, during a lane create, plus `footprint` | decides everything below | minutes; the census is a read-only FSEvents subscriber, root only for the footprint part |
| 1 | Test sandbox parents (`/tmp/st`, `/tmp/sg`) and the test `TMPDIR` onto a no-log image mounted at a short path (limit 56 chars for the sandbox root, 256 for any path) | rows 3, 7 (partly) | Sparse image of 4-8 GiB, only what it holds is allocated. Needs wiring of the existing hot-volume module into `testSandboxParentV1`, attach at boot (the existing image attach stack), disk budget (ledger area) and an exception to the hdiutil guard (`kernelPrograms`, the sandbox `images` rules). Not contained in one stage: provisioning, boot re-attach, Windows and Linux no-ops, budgets and guard tests. No effect on rows 1, 2, 4 |
| 2 | Agent copy discipline: copies of trees go to a path on an image (`.cache/b/o/m/tmp` exists, 2 GiB, empty), never `~/.l`, `~` or `/tmp` on Data; plus a `repo` scratch command that returns such a path | row 1 (the known dominant) | no code; but it is a convention, so it needs a place to be enforced (the guard `scratchRoots`, in enforce mode) |
| 3 | Move `.cache/scratch` and `.cache/test-sandbox` roots under `.cache/b/o/m` | row 7 | the `scratch` ledger area and its sweeper (`repo cache gc`) must follow; small gain (row 7 is negligible) |
| 4 | Dedicated no-log volume for lanes and overlays only (the leak ticket's `~/.lv`) | nothing on its own: lanes are clones of the checkout on Data, so on another volume each file is a full copy (182k files x 9 lanes, 52 GiB logical; 135 s becomes minutes and the disk, 16-19 GB free, fills) | rejected unless combined with option 5 |
| 5 | Checkout itself on a no-log volume (design below) | rows 2, 4, 5, 6 and clones stay near free | high, see below |
| 6 | Shorten lane retention or cap lanes | row 2 | trades standing footprint for delete-plus-clone bursts (rejected in `snapshot-churn-2026-12-04.md` item 3) |
| 7 | Periodic `sudo killall fseventsd` (cron or launchd) | symptom only | root, loses history for every client, clients must resubscribe |

### Option 5 in detail: checkout on a no-log volume
Design: one APFS image (or `diskutil apfs addVolume` in the container) that holds the checkout, `~/.l` lanes, stage overlays and `.cache`, carrying `.fseventsd/no_log` and `.metadata_never_index`, mounted at a stable path. Clones stay within one volume, so the clone economics of rows 2 and 4 are unchanged; only their events disappear.

Costs, honestly:
- Path stability: the checkout path is embedded in repo state (`~/.l/3f08.checkout`, `root`, `dev`, `ino`), the lane hash (`sha256(root)[0:4]`), the overlay hash and the replica. Keep `/Users/ueli/Documents/semio` as the mountpoint of the image, so no path changes. Device and inode change, which invalidates every pin once: lanes, overlays and the `3f08.checkout` record are rebuilt (full clone of 9 lanes, about 20 minutes of load).
- Boot ordering: the image must be attached before the replica, launchd jobs and the dashboard start. A missing mount silently leaves a bare directory on Data; the daemon must refuse to start unless the mount is present (the same check as `readHotVolumeFactsV1`).
- Replica and 50+ machines: the replica on each machine copies over a network store, so the migration is per machine and has to be one machine at a time while the others keep writing. It needs a quiesce, a copy that preserves mtime and mode (the content hashes are unaffected), and a re-adoption. The replica's watch and the resident change journal use `fsevents` with `trust exact`, and the Rust watcher replays dropped deliveries "only on a volume that keeps a persistent event history" (`🔭️watch/🦀️rust/🦀️.rs:455`). On a `no_log` volume that replay is gone: the journal then falls to `unavailable`, stage sync falls back to full walks of 182k files and the churn it was meant to remove comes back as read traffic and CPU. Live events still arrive; only history is lost. This alone can defeat the option unless the watcher's fallback is tested on such a volume.
- git fsmonitor uses live events and should survive; Bun, Vite and nx watchers likewise, but none of this was tested on a no-log volume.
- Spotlight: wanted off for this tree, and `.metadata_never_index` gives that. Finder, Quick Look and `mdfind` lose it.
- Backups: Time Machine and iCloud (`~/Documents` is likely synced or desktop-and-documents-managed) would stop seeing the checkout, which is either a feature (the replica fleet is the backup) or a hole (the single local copy on this machine). The image file itself, if inside `~/Library`, would be backed up whole and constantly changing.
- Disk: the image cap must exceed checkout plus lanes (the 52 GiB logical `~/.l`, mostly shared blocks) with 16-19 GB free on the host. Sparse images do not return space on delete without `hdiutil compact`.
- Cross-platform: macOS only. Windows (NTFS journal) and Linux (inotify) have no equivalent, so this is a macOS provisioning step behind the tool-neutral interface, with the other platforms reporting "not applicable" (as the hot-volume module already does).
- Reversibility: a rollback is another full copy.

Verdict: do not attempt before options 0-2 show that rows 2, 4, 5 dominate. If row 1 (agent copies) and row 3 together are the flood, option 5 buys little and risks the journal.

## 4. Recommendation

1. Today, as root: reset and measure (section 6). That decides what follows and costs nothing.
2. Take row 1 off the Data volume by convention and enforcement (option 2): it is the one writer the leak ticket already ties to the 100-145 % CPU flood, and it needs no volume migration.
3. Then wire the existing hot-volume module into the test sandbox parent (option 1) as its own ticket (provisioning, boot attach, ledger area, guard exception, tests). I judged it not contained enough to generate a stage now: the generator would have to invent an image lifecycle and a budget area, and the evidence that test sandboxes outweigh lane clones is still an estimate. Hence no `fseventsd-churn-stage.py` and no `🗑️generated/v`.
4. Keep lanes and overlays where they are. Park option 5 until measurement shows lane and overlay churn dominating, and prove the journal fallback on a `no_log` volume first.

## 5. Per-machine state and the stale claim to fix

`summary.md` calls the coordinator "done" and puts the remaining workers on a root restart. This host (a worker) has had no restart for 4 d. The workers' sizes depend on the copy workload (row 1) more than on the watch policy, so the restart will not hold there.

## 6. What the user runs

Root-only (needed to read the Data log and to release memory):
```
sudo killall fseventsd
sudo footprint -p fseventsd
sudo vmmap -summary $(pgrep -x fseventsd) | head -40
sudo du -sh /System/Volumes/Data/.fseventsd
sudo ls -la /System/Volumes/Data/.fseventsd | tail -5
sudo fs_usage -w -f filesys -t 60 fseventsd > /tmp/fsevents-fs-usage.txt
```
Read-only, no root (the ticket's own tools in `ELIMINATE-MEMORY-LEAKS-ON-COORDINATOR-AND-WORKER-MACHINES`):
```
sh sample-fseventsd.sh 30 60
swiftc -O fsevents-census.swift -o /tmp/fsevents-census && /tmp/fsevents-census 60 5
```
Run the census three times: idle, during `repo test` of one large suite, and while an agent copies a tree. Group by the prefixes `~/.l/3f08/s`, `~/.l/3f08/st-agent-*`, `/private/tmp/st`, `/private/tmp/sg`, `/private/var/folders`, the checkout. The top prefix decides which option in section 3 proceeds. For the client list: `sudo log stream --predicate 'process == "fseventsd"' --info --style compact` for a minute, and `sudo lsof -c fseventsd | wc -l`.

Do not run the census while memory pressure is critical: run the root restart first, wait two minutes, then measure.
