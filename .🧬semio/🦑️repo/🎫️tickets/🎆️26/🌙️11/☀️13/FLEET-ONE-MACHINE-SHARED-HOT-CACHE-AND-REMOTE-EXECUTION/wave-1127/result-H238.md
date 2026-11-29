READY: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H238/stage (repaired by H247 11:45, see result-H247.md; typecheck passed g1-m11, touched tests pass in a coordinator overlay, platform law passes in the staged world)
READY (typecheck by the train's gate): SP/H238/stage (16 files: 12 changed, 4 new; bases current at 09:20; all touched test files pass on overlays, listed below; no land typecheck ran; gate check pending, train; no stage of the same lane before it, no other staged change touches these files except the older H124/H109/H167 fleet-status stages already in landing-queue: land after them or `--rebase`)

SP = /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad. T = `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION`. Written 11/29 09:25. Read-only on workers; nothing deleted anywhere.

# H238: worker disks (why g1-m02 is full, who else is close), relief, stage

## Verdict in four lines
1. Free disk per worker IS published (`S/v1/origins/<origin>/partitions.json`, `volume.freeBytes/totalBytes`, refreshed about every 10 min) but `repo fleet status` does not show it: that is the monitoring gap. Image fill (used inside an image) and unit-cache retention (`retention.jsonl`) are published nowhere.
2. Why they fill: the seven fixed cache images are allocated at their declared sizes (r 96 GiB, d 36, p 31, t 8, g 12, n 1, o 2 = up to 181 GiB of a 228 GiB disk on g1-m01, m02, m07; m06 158), which leaves 47 to 70 GiB for the OS, the checkout and everything else; on top, `🗑️generated` ticket output that only exists on the worker (never replicated, never swept because its tickets are open) holds 14 to 48 GiB on five workers, and one leaked 56 GiB scratch image on g1-m07.
3. Freed: 0 bytes. Everything provably dead sits on workers, and no product verb reaches a worker (no `repo fleet run`; ticket close would let the existing worker sweep act but is another lane's ticket). The coordinator is not short (141 to 149 GiB free).
4. Staged: free disk + images + ticket output in the worker record and `repo fleet status` with the finding `worker-disk-low`, and a disk-low worker sweeps big idle ticket output (also of open tickets) before it refuses.

## 1. Table (from `partitions.json`, `ready.json`, `sidecar-code.json` in the fleet store, 09:2x; GiB, allocated bytes)
| worker | record age | free / total | images r d p t g n o | ticket output (🗑️generated) | scratch | state, refusal |
|---|---|---|---|---|---|---|
| g1-m01 | 366 min (offline since ~03:21) | 22.9 / 228 | 96 36 24 8 12 1 2 | 0 | 0 | running, stale, not judged |
| g1-m02 | 8 min | **3.5 / 228** | 96 36 31 8 6 1 2 | **22.2** (09/09 PROCEDURAL-3D-END-TO-END) | 0 | waiting, **disk-unfit** (workspace needs 4096 MB, 3022 MB free, 6 h recheck) |
| g1-m03 | 0 | 29.9 / 228 | 54 36 31 8 12 1 2 | 0 | 0 | ready |
| g1-m04 (Linux) | 0 | 37.1 / 465 | no images (directory partitions) | 38.7 (11/22 GET-PUZZLE-PLUGIN) + 29.9 copy under root/hub | 0 | running (tools stage, other cause) |
| g1-m05 (Windows) | 11 | 83.6 / 784 | no images | 0.6 | 1.3 | running |
| g1-m06 | 0 | 21.9 / 228 | 67 36 31 8 12 1 2 | 1.0 | 0 | running |
| g1-m07 | 4 | 23.1 / 228 | 96 27 31 8 6 1 2 | 0 | **56.3** (`h197-udrw-32-*`) | ready |
| g1-m08 | 3 | 20.2 / 228 | 55 36 14 8 10 1 2 | **14.0** (11/10 GET-NORM-PLUGIN) | 0 | running |
| g1-m09 | none | | | | | never provisioned |
| g1-m10 | 4 | 28.5 / 228 | 26 36 9 8 12 1 2 | 0.4 | 0 | ready |
| g1-m11 | 4 | 20.2 / 228 | 40 36 31 8 12 1 2 | 7.5 (11/20 XLSX) | 0 | ready |
| g1-m12 | 3 | **14.3 / 228** | 40 27 31 8 12 1 2 | **48.5** (11/22 GET-PDF-ARTIFACT-EDITOR) | 0 | ready; the folder grew 29.2 to 48.5 GiB in 20 min, a lane writes there: NOT dead |
| g1-m13 | 2 | 39.9 / 228 | 40 27 31 8 12 1 2 | 24.8 (07/23 GET-PROCESS) | 0 | ready |
| g1-m14 | 2 | 38.7 / 228 | 40 30 13 8 11 1 2 | 2.3 | 0 | ready |
| g1-m15 | 1 | 60.8 / 228 | 32 29 11 8 11 1 2 | 0 | 0 | ready |
| g1-m16 | 287 min (offline) | 54.0 / 228 | 30 29 15 8 10 1 2 | 1.2 | 0 | running, stale |
| g1-server | n/a | 141 to 149 / 926 (statfs here) | | | | coordinator; unit cache 2,595 entries, 5.6 GiB after H209 |

Columns not obtainable from the coordinator, so not in the table: size or used of each image (the record holds only the allocated bytes of the backing file `fixed.dmg`; used inside the image is not published), content store size per worker, unit-cache entries live/stale and last gc time per worker (the retention record lives inside each worker's image `.cache/b/r/m/u/retention.jsonl`; `repo fleet status --json --section=retention` answers `null`). Disk refusals now: only g1-m02 (`disk-unfit`); before: 04:11 `disk guard stopped the stage` (floor 3072 MB), ENOSPC and `Partition / has 2.55 GiB free` in its `ready.json` tail.

## 2. Causes
- g1-m02 (3.5 GiB): images 181 GiB + 22.2 GiB of ticket output (35k files, ticket opened 09/09, folder absent on the coordinator) + 6.7 GiB g3d-native + 2.8 GiB replicated ticket scripts. The 4096 MB the workspace stage needs are 0.6 GiB away; the refusal names only `.cache` consumers (cargo store 3.9 GB, nx, repo cache), not the ticket output that is five times larger, and rechecks only after +1 GiB or 6 h.
- Images: every image is allocated at its declared size (elastic images grew to the cap and never shrink); the H233 capacity chain (32 GiB cap, ownership) is staged, not landed.
- Ticket output: the existing worker sweep (`🚦️ready/🧹️ticket-generated`, landed 02:0x, every 10 min, pressure below 34 GiB) keeps every folder of an OPEN ticket "whatever the age" (`decideLocalOutputRemovalV1`: `open-ticket`), and all tickets here are `open`, so 14 to 48 GiB stay on m02, m08, m11, m12, m13, m04.
- m07 scratch: `T/🧰️scripts/H197/hdiutil-test.ts` makes `mkdtemp(tmpdir()/h197-udrw-32-...)` with a 32 GiB UDRW image; the run on m07 (pid dir 61240) was cut and left 56.3 GiB. The leaked-staging sweeper (`🧺️bounds`, prefix rule) does not know that name.
- Unit cache: not a cause now. The 05:30 H209 landing set `staleness.mode` to `enforce` with bounds (6000 keys, 7 days). Watchers are detached children of compile launches with `watchMaximumMilliseconds` 7,200,000 (2 h), so every pre-05:30 watcher ended by 07:30 and any later one reads enforce; the roles of all reachable workers run the current code (sidecar-code.json: `current`, started 08:52 to 08:58). The coordinator's own sweep log shows `mode enforce` since (retired 106, 114, 0). Per-worker retention could not be read (see gap 3).

## 3. Relief without touching a worker (what exists, what I did)
- Each worker collects on its own: ready role stage guards (`disk-collecting`, then `disk-unfit` after every derivable cache was collected: cargo store, nx, cache gc incl. unit-cache reclaim for image `r`, CAS), the 10-min ticket sweep, image relief while a stage runs. All already ran on m02 and found nothing more to take; its refusal is correct for what they know.
- Reload of policy: no verb is needed or exists. The H209 landing touched the unit-cache gc module, loaded by watcher children and by `reclaimUnitStorageV1` in the ready role's recover path; the ready role closure restarts within 15 min of an edit (H80 rule, all roles restarted 08:52 to 08:58). If a verb were wanted: `repo fleet roles restart --origin` does not exist; smallest product change is a request record in the fleet store (`S/v1/origins/<o>/reload.json`, written by `repo fleet reload <origin>`, read by the ready role on its heartbeat), but nothing needs it now.
- By hand: nothing. I did not delete inside images or the store. Reachable only by tickets owners: closing their tickets (m02 09/09 PROCEDURAL-3D, m13 07/23 GET-PROCESS, m08 11/10 NORM, m11 11/20 XLSX) makes the existing worker sweep remove the folders after 30 min idle (pressure) with no holder; or the stage below, which does it for open tickets too. Not done: other lanes' tickets.
- Candidates and why not freed: m02 22.2 GiB (ticket open, cannot prove its writer gone from here), m07 56.3 GiB (dead by name and lane, pid liveness on m07 unreadable), m12 48.5 GiB (alive, growing).

## 4. Stage SP/H238/stage (tests, where they ran)
(a) fleet status
- `🚢️fleet-status/💽️worker-disk` (new): pure `fleetWorkerDiskV1` (record to `{ageSeconds,freeBytes,totalBytes,imagesBytes,ticketOutputBytes,largest}`) and `fleetWorkerDiskLevelV1` (`unknown|stale|ok|low|critical`), fixture 🧫️fixtures (10 cases incl. a trimmed real m02 record, every boundary), independent oracle 🐍️.py, test with the end-to-end report (finding warn/alert, en/de text, summary row `diskFreeBytes`, worker text line, stale not judged, reader skips missing/oversized/broken records).
- Schema: policy `findings.workerDiskLowBytes` 24 GiB, `workerDiskCriticalBytes` 8 GiB, `workerDiskStaleSeconds` 1800; definition `WorkerDisk`; optional `disk` on both worker rows; `diskFreeBytes` on the compact worker row; texts `finding.worker-disk-low`, `workers.disk`, `workers.disk.stale`, `summary.disk` (en/de). Reader `readFleetWorkerDisksV1` reads `partitions.json` from the store; a worker needing attention for disk shows in the summary; the finding is in `repo fleet status` (summary and `--json` findings).
- The existing Python oracle of fleet status now seeds `disk` rows and judges the finding independently (the test "every finding text is produced by a seeded case" demands it).
(b) collect before refusing
- Decision table (`🧼️workspace-cleanup/🏠️local-outputs`, schema + TS + oracle + fixture, 9 new vectors): an open ticket's folder is removable only under pressure when at least 1 GiB (`openPressureMinimumBytes`) and idle 24 h (`openPressureIdleMilliseconds`) with no holder (`open-pressure`, new reason with en/de text); unknown tickets, held and holder-unknown stay refused; the `open-ticket` text no longer says "never".
- Sweep (`🧹️ticket-generated`): measures open folders only under pressure, with the 24 h window; new test builds sparse 2 GiB folders (removed under pressure, kept calm, small, recent, held).
- Ready role `recover`: before the registry collectors of a space shortage it runs the same sweep with the measured volume, so a disk-low worker takes dead ticket output before it says `disk-unfit`; the typed refusal still comes only after everything failed.
- Passed on overlays (coordinator, one file at a time, load 31 to 39, no worker had headroom, so "ran HERE"; the fleet-status file ran on g1-m07 and g1-m12): worker-disk 6/0, local-outputs 9/0, ticket-generated 13/0 (twice), fleet-status 37/0, ready disk-recovery and image-guard (import the staged ready file) pass, overlay syntax check of 18 files. The first fleet-status run failed twice, both fixed: proof-tool path of a Python oracle (overlay artefact) and the oracle lacking the finding (stage fault, fixed).
- NOT run: land typecheck (the 08:32 ban on windows editing the live budgets table; the train's gate typechecks in an overlay), `repo land check`, the ready role end to end with a real short volume, Windows/Linux paths of the sweep (the code is the existing one).

## 5. Gaps still open (not staged)
1. Image used/free per worker (statfs of each mounted image, as `fleet status` storage does for the coordinator) in the published record.
2. Unit-cache retention per worker (mode, last sweep, live/stale/aged counts) in the published record and in the `retention` section (null today).
3. The `disk-unfit` consumers list does not name ticket output and scratch temporaries; the 56 GiB leaked `h197-udrw-*` image needs a prefix in the leaked-staging bound (or the test must clean up in `finally` and use the harness tmp).
4. Images never shrink after the caps change; H233 chain still to land; `repo cache gc` hole-punching only runs on an idle image on the worker.
5. A product verb to ask one worker to run a collection (or reload) from the coordinator: none; today only the replica and the fleet store carry anything.
6. m01 and m16 are offline (6 h and 5 h old records): their 22.9 and 54 GiB are not current.

Scripts: T/🧰️scripts/H238 (stage-a.py, stage-b.py, stage-oracle.py, fixture-disk.py, make-proof.py). Proof overlays and slot removed.
