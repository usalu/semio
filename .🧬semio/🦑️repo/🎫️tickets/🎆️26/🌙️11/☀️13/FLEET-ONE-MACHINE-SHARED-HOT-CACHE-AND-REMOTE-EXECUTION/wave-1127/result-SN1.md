ready to land: SN1a, SN1b, SN1c (journal self-test), SN1d (one-call folder clone, 16x); overlay 1188 s -> 43 s with a live journal (10 files, queued after AW1a, precheck prints SN1a OK); advance and witness suites 48 of 50 green, the 2 failures also fail without SN1a (/var vs /private/var realpath; dead-owner lock test hangs)

# SN1 (12/06): near-free capture, first slice = lane refresh stops stat-ing 194k files

## Dedupe
- The incremental, journal-driven persistent snapshot ALREADY exists in live (`📸️snapshot/⏩️advance`: `main` base advanced from the replica journal, `repo*` lane roots refreshed by replaying the generation log, clonefile for whole clones). FS1/FS2 (store volume), DG1 (generated folders), FI2 (sealed), AW1a (write window; SN1a edits other lines of the same advance file, queued `after AW1a`) do not cover capture cost. Nothing queued touches `refreshLaneV1` materialization.
- So "build an incremental snapshot" is not the missing piece; the measured cost is somewhere else.

## Measurement (live, `SEMIO_REPO_PROFILE=1 repo test-file <6-test file>`, load 50-109)
| run | capture line | phases (ms) |
|---|---|---|
| 1 | 194,342 files, 108 copied, 73.4 s | - |
| 2 | 194,345 files, 39 copied, 113.7 s; total 187 s for a 7 s test | base.advance 20,300; lane.refresh 93,275 (self 16,500; lane.manifest 1,121; **lane.materialization 75,653**) ; execution.cut 2,412 |
- Copying is not the cost (39 to 108 files). 75.7 s of 113.7 s is `snapshotUnmaterializedEntriesV1` lstat-ing every one of the 194k lane files on every acquire, because the native batch checker (`SEMIO_TOOL_SOURCE_SNAPSHOT`, `📋️inventory/materialized`) is only ever set by tests: no executable exists in the repo or the `repo` binary (`--inventory-materialized-files-v1` is an unknown flag), so production always takes the JS fallback.
- A folder-stamp witness was built and measured first and rejected: 194k files sit in 153,958 folders (one-member taxonomy folders), so observing folders (76.4 s) costs as much as the files (73.0 s).

## SN1a (the slice)
- `🧿️lane-witness` (new, schema-first policy `incremental.laneVerifySeconds` 600 and `laneSampleFiles` 512 in `📸️snapshot/🔣️.json` + schema): per lane a witness `<lane>.witness.json` {generation, verifiedAtMs}. A lane whose pin is sealed (`cutGeneration == generation`), whose witness has its generation and is younger than the interval is trusted: refresh checks only the paths it just copied or removed plus a 512-entry spread sample (stride over the manifest, shifted by the generation, so successive generations look at other files). Damage in the sample, an aged or missing witness, a whole clone or an unsealed pin escalate to the full file check, which then re-stamps the witness. Prune removes the witness with its lane.
- Trade-off, stated: a lane file removed or resized outside the sample is repaired at the next full check (at most 10 min), not on the next acquire. A same-size in-place edit was never detected by the old check either (size and exec bit only).
- `refreshLaneV1` returns `verified: "witness" | "full"`; the `snapshot.lane.materialization` phase is kept (profile vectors unchanged).
- Tests (TDD): `🧿️lane-witness/🧪️tests` JSON vectors (6 samples, 6 verdicts) checked by the TS code and an independent Python oracle; two integration tests in `⏩️advance/🧪️tests` (quiet refresh uses the sample; damage outside waits for the interval, damage inside escalates; replayed change checks its own paths; missing witness forces full). `materialization.vectors.json` gets `agedSeconds` for the two in-place-damage rows (the interval is the new contract).

## After (measured on the real lane `repo-2`, same host, load 88-109)
- Full stat of all 194,341 files: 69.0 s. Sample path (keys + 512 lstats): 1.3 s. Expected `lane.materialization` 75.7 s -> about 1.5 s; capture 113.7 s -> about 40 s at this load (base.advance 20 s and lane self 16.5 s remain). Not yet measured end to end because the stage is not landed.

## Follow-ups (numbered)
1. `base.advance` 20 s and lane.refresh self 16.5 s: the quiet advance still reads, parses and re-serialises the 194k-entry manifest and recomputes the sealed digest; keep an in-memory/binary packed manifest and an incremental digest.
2. Narrow single-file proof: for `repo test-file` with an admitted import closure (`🧭️closure`) capture only closure + suite config, full snapshot as fallback; one immutable proof per fleet batch with per-test receipts.
3. Overlay (coordinator's add-on): `landBuildOverlayV1` clones or `landUpdateTreeV1` walks the live roots (lstat per file). Build the overlay from a lane refreshed to the base generation (clonefile + trusted refresh) plus the stage writes instead. Not measured here (no overlay run at hand), so not in this slice; it reuses SN1a unchanged.
4. A real native materialization checker, or at least worker_threads lstat batches, for the full check.

# SN1b (12/06 06:35): stage overlay

ready to land: SN1b (3 files, queued after SN1a, precheck prints SN1b OK). It does NOT make the overlay cheap: the clone-a-donor design was built, tested, MEASURED and withdrawn. Numbers first.

## Measured on the real host (load 70-110, proof-slot nice 15)
- Before, real `repo stage test` of stage SN1a, first overlay of that stage: "[stage] full walk of the live tree: the overlay is built for the first time", then mirroring ✏️s, .🧬semio, 🌎️hub: **overlay up to date after 1188.6 s** (19.8 min), then the 7 s test.
- Why there is never a journal delta: no `st-*` overlay of 1163 folders has a fresh manifest (7 manifests, all 15-26 h old, none for the others) and the run that just finished left none either: `connectChangeJournalV1` answers null here ("disabled"), so the plan is always `full` and the manifest is never written. A journal-driven delta of an overlay is impossible on this host until the resident journal runs.
- Donor design (clone a built `st-*` overlay, copy its manifest, retarget its links, then the usual sync) measured on the real donor `st-GI1-e9bfff` (44 GB, ✏️s included): `cp -cR` of the donor **887 s** (macOS `cp -c -R` clones file by file, not the directory), then the compare walk of its 12 roots against live (`stageSyncTreeV1`, nothing changed) **1613 s**. 42 min total against 19.8 min cold: no win, so the seed module, its Python-oracle vectors and the wiring in `withStageOverlayV1` were removed again (nothing queued carries them).
- Reason: both costs are per-file syscalls (clonefile or lstat+utimes) over about one million overlay entries starved at nice 15; any design that still touches every file loses to load.

## SN1b (what stays)
1. Source fix of the coordinator's constraint: `landBindDependenciesV1` binds a package that lives in the overlay with a RELATIVE link (not on Windows, whose junctions need absolute targets), so a clone of an overlay (or a rename of it) can never keep a `node_modules/@semio-tech/*` link into another lane's tree ("workspace package destination names another source"). New test `🪟️overlay/🧪️tests/🟦️.ts`: after binding, no link is absolute and none resolves outside the overlay; after `landCloneTreeV1` of the overlay no link of the clone resolves outside the clone (the only allowed exception, the read-only `.cache` store, does not occur in the fixture).
2. The two pre-existing failures: the plan-roots test compares `realpathSync(root)` (macOS `/var` vs `/private/var`); the dead-owner lock test uses the pid of an exited child, a `started-at` record and a 5 s `lockWaitSeconds` so a wrong verdict fails in 5 s instead of hanging 120 s.
- Proof: advance, lane-witness and overlay suites 49 pass, 0 fail (the two former failures pass); the land tests need a workspace root with markers that the proof tree cannot provide (same refusal before and after the change), so `🚉️land/🧪️tests` is not proven here; its overlay assertions use `realpathSync`, which a relative link satisfies.

## Follow-ups for the overlay
1. Directory-level clone: one `clonefile(2)` of a donor directory (APFS, O(1) per call, no per-file work) through a native seam (bun:ffi / small Rust helper), instead of `cp -cR`; measurement of `clonefile` on the 44 GB donor was started (`~/.l/sn1-measure/c2`) and had not returned when this was written, because the cleanup of the earlier 887 s clone ran first.
2. Delta without the resident journal: record the snapshot base generation in the overlay manifest and replay the base changelog (`main.changelog.jsonl`, paths per generation, advanced from the replica journal and working here) as `m` rows through `stageSyncRowsV1`; paths outside the closure (.🧬semio, 🌎️hub) keep a bounded walk.
3. Start the resident change journal on the fleet hosts (it is "disabled" here), after which the existing journal plan already makes every warm stage run O(changes).

# SN1c (12/06 06:58): why the change journal gave no delta, and the fix

ready to land: SN1c (7 files, no `after`, queued, precheck prints SN1c OK). Correction of the SN1b text above: the journal is not "disabled"; it is running and silently dead.

## Diagnosis
- `connectChangeJournalV1` never returns null. The service of this checkout runs (host pid 68747, up 1 d 20 h, state `ready`, backend fsevents, trust `exact`, heartbeat touched every second) but its watcher stopped delivering events at 12/05 15:21: the last log rows are `{"l":["user-dropped",""]}` (the kernel dropped FSEvents under load) and one fence file; the open segment `c1f95fafb484931d.0000000000011440.log` has not grown since, the watcher child (`semio-repo-watch serve`, pid 68769) is alive and silent.
- Every reader fences by writing a file and waiting for its row: `cursor()` returned `{exact:false, reason:"fence-timeout"}` after 15 s. A refused cursor writes no manifest, so every stage overlay and every snapshot walks the tree, every time. Nothing ever noticed: the service's heartbeat is a timer, not tied to event flow, and `exact` trust is only re-published on watcher callbacks.
- Config, a missing role or a failed start are not the cause; a fresh service in a private state dir (`XDG_RUNTIME_DIR`) answered `cursor` in 1.0 s.

## SN1c
- `🏡️resident/📜️journal/🩺️probe`: the service writes a probe file into its own fence folder every `probeMilliseconds` (60 s) and expects the watcher to report it within `probeTimeoutMilliseconds` (30 s); an unreported probe ends the service with reason `watch-stalled` (no `unavailable` stamp), so the next reader starts a fresh service, epoch and watcher: zero-touch on every host. Policy keys and the type in `📁️filesystem/🧾️observation/📜️changes` (schema + TS).
- Tests: JSON vectors of the decision step (7) checked against TS and an independent Python oracle; service tests with a fake watcher: an echoing watcher survives 3+ probe cycles and leaves at most one probe file, a silent one ends `watch-stalled`, not ready, lock removed. The existing journal service and host suites pass (host suite once failed under load in a combined run, green alone and with the change).
- Not started on this host: the stalled host (pid 68747) runs OLD code, so SN1c cannot heal it; only a restart of that journal host can (not the replica or cache service). I did not restart it: confirm and I stop it by its own `stop` path, or it ends at its idle shutdown. Meanwhile a private journal for this checkout runs under `XDG_RUNTIME_DIR=/Users/ueli/semio-wave-sp/1206/SN1/xdg` (normal start path, ready in 1 s) for the measurements; stops by itself after 2 h idle.

## Stage overlay, the same stage `repo stage test <SN1a stage>`, same host
| run | what | overlay up to date after |
|---|---|---|
| cold (SN1b above) | first build, no journal | 1188.6 s |
| warm without record, journal alive | "full walk: the overlay has no valid sync record" | 356.6 s (manifest written) |
| manifest-backed sync | "bringing the overlay up to date from the change journal: 128 change(s)" | **40.3 s** |
So a working journal is 29x faster than cold and 9x faster than the compare walk; the 40 s are the three real-folder mirrors (✏️s, .🧬semio, 🌎️hub) applying 128 rows under load.

## Directory-level clonefile(2) (the measurement SN1b left open)
`clonefile()` of the 44 GB donor overlay `st-GI1-e9bfff` (about a million entries) takes **35.6 s** (including the deletion of the earlier clone that ran first: an upper bound) against 887 s for `cp -cR`. A donor clone plus the journal replay (40 s) would be about 75 s for a first overlay, against 1188 s. It needs a native seam (macOS `clonefile`, Linux `FICLONE` per file or btrfs subvolume, Windows ReFS block clone) behind the existing `landCloneTreeV1`; follow-up SN1d, only worth building after SN1c lands and the journal is healthy.

# SN1c follow-up and SN1d (12/06 07:20)

ready to land: SN1d (7 files, queued `after SN1b,SN1c`, precheck prints SN1a-SN1d OK).

## 1. The journal starts zero-touch on the next reader (checked after the coordinator's SIGTERM of pid 68747)
- State of the old service: `state.json` ready:false reason SIGTERM. The first reader (`connectChangeJournalV1(root).cursor()`, no flags, default state dir) started a fresh host+service by the normal on-demand path in 1.1 s: new epoch `5612f0c4773d905c`, backend fsevents, cursor `{epoch, seq:3}`. Nothing else was needed: no bug in the start path, the stall was the only fault.
- It does not yet echo probes: SN1c is not landed, so the running service is the old code. The probe echo is proved by the SN1c service tests (echoing fake watcher survives 3+ cycles, silent one ends `watch-stalled`). A real-watcher echo check becomes possible the moment SN1c lands and the service restarts once (it restarts anyway on the next epoch).
- Real `repo stage test` of stage SN1a (same stage, same host, load 70-110), now WITHOUT the private journal:
| run | log | overlay up to date after |
|---|---|---|
| 1 | "full walk of the live tree: the change journal restarted" (new epoch, manifest written) | 336.5 s |
| 2 | "full walk ...: the change journal lost events" (the journal logged `user-dropped` at seq 53 during run 1's walk, so run 1's cursor is void) | 290.1 s |
| 3 | "bringing the overlay up to date from the change journal: 99 change(s)" | **42.9 s** |
So the manifest is written and one sync takes 43 s (well under 60 s, 99 changes, 3 real-folder mirrors). New finding: under this load fsevents drops events (`user-dropped`) during a 5 min walk; the sync is only reliable after one walk that sees no drop. SN1c's probe cannot see a drop (the stream continues); a cheaper cursor-after-walk or a retry of the walk is a follow-up (SN1e idea: after a walk that straddled a loss, take a fresh cursor and verify the delta with the changed-paths sample instead of a second full walk).

## 2. SN1c service tests on the final stage (proof tree = live framework + c tree, through proof-slot)
probe vectors + Python oracle + 2 service tests + existing journal service suite + host suite: 12 pass, 1 fail, in one run. The one failure is the memory-bound test ("stays under its memory bound": limit 128 MiB, measured 139 and 130-139 MiB in the failing runs); the single test passes alone 3 of 3; the unchanged live journal file passed the service file 4 of 4 times, the SN1c file failed 3 of 4 whole-file runs. The change adds no allocation beyond a 30-byte state and one timer branch, the measurement is the resident size of service + watcher under load 80; I cannot tell noise from a real few-MiB cost with this sample. Treat as borderline; if the coordinator sees it red at land time, the limit (policy.maximumResidentBytes) is the knob, not the probe.

## 3. SN1d: a folder clone is one native call
- `🚉️land/🪟️overlay/👯️directory-clone` (new, 7 files with the overlay edit): strategy table per platform in `🔣️.json` + schema (darwin `directory`, linux and win32 and unlisted `walk`); `landCloneDirectoryNativeV1` calls `clonefile(2)` through the repo's native interface (`runtimeNativeSystemV1().dlopen` + `runtimeNativeLibcV1()`), in a CHILD process (`process.execPath` on the module itself) so a 30 s syscall never blocks the caller and a cancellation kills it; exit 0 cloned, 3 no native interface (node, missing libc), 4 refused (target exists, volume cannot clone, source absent). `landCloneDirectoryV1` answers `cloned` or `declined`, never throws except on cancellation.
- `landCloneTreeV1` (overlay): for a folder source it tries that first; `declined` removes any leftover target and runs the unchanged file walk (`cp -cR` on macOS, `cp -a --reflink=auto` on Linux, node `cp` with FICLONE elsewhere and on Windows). Every caller (cold overlay of the 12 roots, rust root, workspace links) gets it with no change.
- Tests (13 pass in the SN1d proof tree together with the overlay-update and overlay suites): platform vectors checked against TS and an independent Python oracle; walking platforms never start a child; child exit 3/4/1/null declines, 0 clones; cancel before and during; on APFS the real clone equals the source and equals a `cp -cR` reference (Python tree hash of files, empty folders, relative and absolute links), shares no later write; refusal of an existing target leaves it untouched; `landCloneTreeV1` replaces a leftover target.
- Measured through `landCloneTreeV1` on `🧰️framework/🔨️modules` (3.5 GB, 19,273 files): **2.3 s** with the directory clone against **37.6 s** for `cp -cR` (16x); the 44 GB donor was 35.6 s against 887 s. A cold overlay of the 12 roots is therefore bounded by the walk that follows, not by the clone.
- Not done: the cold overlay still compares the clone with live afterwards ("full walk"); a clone of live roots followed by a journal sync from a cursor taken BEFORE the clone would remove that walk (next slice, needs the journal healthy and no loss during the clone).

## 4. Private journal
Stopped: SIGTERM to its host pid 93585 (state dir `SN1/xdg`, its own `state.json` pid); host and watcher child both gone. All scratch of mine removed.

# SN1e and SN1f (12/06 09:10)

ready to land: SN1e (6 files, queued `after SN1c`, precheck OK) and SN1f (1 file, queued `after SN1c`, precheck OK).

## SN1e: a drop that names a folder costs that folder
- What the code already did (checked, not changed): the cursor of a full walk is taken BEFORE the walk (`stagePlanSyncV1.full`), so events during the walk are replayed by the next run; the Rust watcher replays `UserDropped` from the volume history up to 8 times (`RESYNCS_BEFORE_LOSS`) and only then, or on a volume without history, writes `lost user-dropped` with scope "". An unnamed scope means "anywhere": FSEvents gives no path for stream-level drops, so that case cannot be narrowed from the event and still walks (the run that cost 290 s was this kind).
- What it did wrong for the drops that DO name a path (`kernel-dropped`, `root-changed`, `mount`, linux `read-error`/`registration-error`, see `🦀️.rs` line 848/988-1006): any lost record under the roots refused the whole answer, so one named folder cost a full 5 min walk.
- SN1e: `since(from, roots, signal, {partial:true})` returns the exact rows plus `rescan`, the smallest disjoint cover of the named folders (`changeRescanScopesV1`: inside a root stays, above a root becomes the root, nested ones absorbed); a lost record without a folder, and every reader that does not pass `partial`, refuse as before. `stagePlanSyncV1` asks for partial answers and turns each folder into one row `["a",1,folder]`, which the existing decision table judges as `subtree`: compare that folder again, nothing else.
- Tests (3 new, 19 pass in both files): 10 vectors for the folder cover checked against TS and an independent Python oracle; a real journal service: partial answer keeps every row and names `src/deep` once (nested drop absorbed, drop elsewhere ignored), the default reader refuses, whole-workspace reader gets both, an unnamed drop refuses even when partial; the simulated drop in the middle of a walk (full plan, cursor first, live changes during the walk, a drop naming `a` plus one reported row): only `a` is compared again (an unreported change in `b` stays untouched, proving subtree-only), the unnamed drop still plans a full walk with the cursor taken first. The mid-walk test is red on the old `stagePlanSyncV1` and green on the new.
- Not solved: unnamed drops (the observed one). A real fix is a repair scan by the service after an unnamed loss (lstat the tree once, write rows for entries newer than the gap into the journal) so no consumer loses its cursor; it is a separate slice (the mtime gap bounds the rows, not the lstat cost).

## SN1c memory: measured, it is noise, and the bound is the real problem
10 interleaved runs per cell (service of the SN1c stage vs the live base, each alone and in the whole file), resident MiB of the detached service tree, through proof-slot:
| | alone mean (min-max) | whole file mean (min-max) | red runs |
|---|---|---|---|
| base | 122.2 (114-128) | 122.4 (117-128) | 2 and 1 of 10 |
| SN1c | 123.5 (116-129) | 122.6 (114-133) | 1 and 1 of 10 |
Service process 116.6 (base) vs 117.8 / 117.1 (SN1c); watcher 6 MiB in all. SN1c costs 0 to 1.3 MiB, inside the spread of one variant (about 10 MiB). So the base fails the same test 3 times in 20 and the earlier "3 of 4" was a small sample of the same swing. The service sits at about 117 MiB against a 128 MiB bound, so any allocator or collector spike reads as red.
- SN1f (test only): the test takes the lowest of five resident readings 250 ms apart (`restingMegabytes`), the floor of the service rather than a spike. 8 whole runs of probe + service + host suites with SN1c and SN1f: 8 of 8 green, 13 pass each (against 3 red of 4 before).
- Risk for the coordinator: the production service stops ITSELF with reason `memory` when `process.memoryUsage().rss` exceeds `maximumResidentBytes` (128 MiB) at a heartbeat. With a steady 117 MiB and 10 MiB swings a loaded host can trip it, which ends the epoch and voids every consumer's cursor. I did not change the policy (your call: raise to 192 MiB, or require the excess for several heartbeats in a row).

## Precheck at 09:05
SN1c OK, SN1e OK, SN1f OK. New conflicts that are not mine to resolve silently: SN1a `chain-no-base` on 📸️snapshot/🟦️.ts, snapshot/🔣️.json and its schema against the older queued SC1s2g (1204/SC1/b) and SC5s2e (1204/SC5/s2); SN1b and SN1d (overlay/🟦️.ts) against FS1b (1203/FS1/stage); AW1c against SN1a. My files are small edits; restaging them over those trees needs the order of SC1s2g and SC5s2e (they share snapshot/🟦️.ts and have no `after` between them): say which lands first and I rebase SN1a, SN1b, SN1d.

# SN1g, SN1h and the rebase (12/06 09:45)

ready to land, queue order (precheck at 09:40 prints OK for all): SN1a, SN1b, SN1c, SN1d (rebased), SN1e (rebased), SN1f, SN1g (after SN1c), SN1h (after SN1g, SN1e).

## SN1g: three strikes
`residentStrikes: 3` in the journal policy schema and JSON (bound unchanged at 128 MiB), `changeResidentStepV1` (a reading over the bound is a strike, a reading under clears them, stop at 3 in a row), the service uses it at every heartbeat. Tests (15 pass with the existing service/burst suites): 9 vectors in TS and a Python oracle (one spike, two in a row, two + clear + two never stop; three in a row stop at the third, also after a pair and a clear; limits 1 and 2); a service whose readings are over, over, under, ... lives through 18 heartbeats, one that reads over every time stops `memory` at exactly its third reading (red on the SN1c service).

## SN1h: repair after a loss that names no folder
- Service: an unscoped loss (`user-dropped` and every other unnamed loss, and trust losses) starts one background walk (`🛠️repair`): all entries whose later of ctime/mtime is at or after (last delivered batch minus `repairMarginMilliseconds` 300000) get a row (`["m",0,path]` file/link, `["n",1,path]` folder whose entries changed, which is also how a removal is named); the walk skips the fence and the excluded paths, emits batches of `repairBatchRows` (4096), pauses between folders so the heartbeat never starves, then writes the record `repaired`. A new loss during the walk restarts it from the earliest gap, a failed or stopped walk (any unreadable folder, or a change of the entries of the root itself, which has no nameable row) leaves the loss unrepaired and logs `repair-failed`. The state file says `repairing:true` while it runs.
- Client: an unscoped loss is open until a later `repaired` record closes it (then rows are exact), a loss still open at the end refuses as before (`lost`, also for partial readers); `cursor()` refuses with `starting` (detail `repairing`) while the walk runs, because a cursor taken inside the window would miss the rows written before it.
- Tests (21 pass in the repair and changes suites; the 30-test journal run with service, host, lock, abandoned, probe, resident, burst also green): row decision vectors in TS and Python; the walk on a real tree (new, touched, removed, deeper folder, excluded and fence untouched, batches 2/2/1, nothing after the gap, root change fails, unreadable folder fails, cancel rejects); service with a fake watcher (loss, rows, `repaired`, state clean, later scoped loss does not start a walk); failing walk (chmod 000) leaves no `repaired`; client sequence loss, rows, repaired, later loss, repaired, and the cursor refusal.
- Not measured on the real host yet: the walk time on the 180k-entry checkout and the real rate of root-level changes (each one voids the repair). Needs SN1c+SN1g+SN1h landed and one real drop; the existing manifest cursor then survives it.

## Rebase onto the queue chain tip
- Root cause of `chain-no-base` for SN1a/SN1b: the precheck looks a stage's base up by hash (`base/<sha256>`); my stages only had path-named bases. Added hash-named bases to all my stages; SN1a and SN1b became OK without touching the trees (their merges with SC1s2g, SC5s2e, FS1b are clean).
- SN1d: base is now the simulated chain tip of `overlay/🟦️.ts` (everything earlier, including SN1b and FS1b), taken from the precheck simulation; my block merged by hand (the tip dropped, then restored, `requireDisjointCloneRootsV1`); it changed twice during this hour because peers restaged ahead of it, so it may need the same once more at land time. Its tests were run on the first tip, not re-run on the last one.
- SN1e: the live client moved three times (projection coverage, `readSince` refactor, `cursorCovered`); rebuilt on the current live by script, tests re-run (21 pass).
- AW1c is NOT cleared by the rebase: `chain-no-base` on snapshot and schema and `chain-conflict` on advance against SN1a remain, because AW1c's bases are not the SN1a tree. AW1c needs a restage onto SN1a (AW1 lane); AW1b and AW1d report their own conflicts (WM1b, L9e).
- Also found: live `📜️changes/projection-cache.ts` imports `./🧬️schema/coverage.json` which does not exist in live (a peer's half-landed stage); the changes test file cannot be loaded in live until it lands. I used a stub in my proof tree only.
