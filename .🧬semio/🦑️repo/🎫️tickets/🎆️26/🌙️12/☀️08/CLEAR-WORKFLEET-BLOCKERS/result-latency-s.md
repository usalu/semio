# Result latency-s: single-file `repo test-file` takes 10 to 13 minutes

## Finding

The 185k-file source clone is not the dominant cost. Per-run timelines show three costs in this order:

1. **Remote offload bounce loop: 400 to 660 s per file.** This is the dominant cost.
2. **Snapshot base-lock queue: 60 to 120 s per run.** Cold-lane clones add 135 to 208 s on top, held under the same lock.
3. **CLI boot, sealed-implementation promotion and the gate: 10 to 85 s** under load 55.

The test itself runs 0.7 to 28 s.

### Timelines (run logs in `.cache/f/runs/<id>/`, plus timestamped probes)

| Run | Total | Promotion | Snapshot | Remote offload | Test |
|---|---|---|---|---|---|
| `…T123159…-nv39f3` (2 files, build-sealed) | 1003 s | n/a | 207.8 s: cold lane repo-5 whole clone, 197092 entries | ~750 s of 787 s `test-file` stage: "running on another machine / waits for a machine" repeated 7 times, then `no-idle-machine`, run here | 10.1 s + 27.7 s |
| `…T121828…-xbieix` (leaked-processes) | 348 s | 57.9 s + 16.9 s | 135.2 s: cold lane repo-3 whole clone | ~100 s of the 108 s stage | 2 s |
| `…T124835…-uj8ahk` (toolchain) | 676 s | 32.3 s | 9.2 s (warm lane, 8 copied) | ~597 s (8 notices pairs, then `no-idle-machine ... not-ready`) | 0.7 s |
| probe `before-1` (status test, load 55) | 217 s | n/a | CLI boot 84 s, then 120 s base-lock wait that timed out (`snapshot-base-lock-busy`), ran on the live tree | 8 s | 4 s |
| probe `before` (shared-generation test, old tool) | 806 s | n/a | 9 s boot + 121 s base-lock queue | 663 s, with timestamps: stage flips at 141, 144, 307, 393, 556, 703 s | 5.6 s |

### Root causes

1. **Bounce loop (dominant).** `offloadCheckoutTestV1` ships the file with `deadlineMilliseconds = budget + 120 s`, which is the whole running budget of the file (about 1000 s). When a worker declines or drops the action, the scheduler requeues it. The stage goes EXECUTING -> QUEUED -> EXECUTING again, and each bounce costs 85 to 165 s under load. Nothing capped the bounces, so a 4 s test waited until the fleet gave up with `no-idle-machine`. Every one of the ~20 agents repeated this independently, because nothing remembered that the fleet had just had no headroom.
2. **Base-lock serialisation.** `snapshotAcquireV1` holds the exclusive base lease for the advance and also for the lane refresh.
   - A cold lane clone (135 to 208 s) blocks every other command. After the 120 s `lockWaitSeconds` those commands fall back to the live tree.
   - The shared-generation shortcut (`snapshotSharedAdvanceV1`, a peer's generation that began after my arrival) was disabled whenever the command named any path. `test-file` always names its file, so every run advanced the base serially, 9 to 60 s each.
3. **Lane pool of 8** against up to 20 concurrent agents. Surplus commands take `repo-<pid>` lanes that are cold and pruned again, so each pays a whole clone under the lock.

## Fixes (all clean, no compat shims)

1. **Requeue cap for unqueued test files.** New policy `wait.maximumRequeues` (1) in `🌐️remote-execution/🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json`.
   - `🔌️client/🟦️.ts` counts EXECUTING -> QUEUED returns through a dedicated placement `AbortController`. On exceeding the cap it aborts the operation and returns `local("no-idle-machine", detail.bounced)`, in English and German.
   - Queued gates (`queue:true`) are unchanged.
2. **Fleet-saturation memo.** `wait.saturatedSeconds` (120) and `wait.saturatedFile` (`offload-test-saturated.json` in the memo root).
   - `🚦️gate/🟦️.ts` has new `checkoutTestSaturatedV1` and `recordCheckoutTestSaturationV1`, and `checkoutTestGateV1` takes `saturated`. It returns `fleet-saturated`, so no remote attempt is made within the window. Mode `never` keeps its own reason.
   - `🔬️test-file/🌐️remote/🟦️.ts` records the saturation after any `no-idle-machine` outcome and passes the memo to the gate. One saturated moment now costs one attempt per machine per 120 s, not one per file and command.
3. **Shared generation for named paths.** New `snapshotNamedInSyncV1` in `📸️snapshot/⏩️advance/🟦️.ts`.
   - `snapshotAcquireV1` shares a peer's generation when the command names only files whose live identity equals the manifest row (or both are absent). Named directories still force an own advance.
   - A test file the caller just edited is still verified against the live tree, so correctness is unchanged.
4. **Lane pool 8 -> 20** (`📸️snapshot/🔣️.json` `storage.maximumLanes`), matching the fleet concurrency cap. Surplus commands no longer create cold `repo-<pid>` lanes.

Not changed:
- **Capacity admission.** It was never the wait: `admitted test-file: 1 job(s), 512 to 1180 MB` appeared within 0.1 to 0.5 s in every run, and `waitedMs` was 148 in the one that reports it.
- **Lane refresh outside the base lock.** This would need reader/writer semantics on the base tree, which an advance mutates in place. That is a larger redesign, so I left it.
- **Latency budget.** `repo bench latency` already budgets `test-file` (`wallMs 45000`, `source 3000`, `other 4000` in `📏️incremental/🏎️bench/⏲️latency/🎯️budgets/🔣️.json`). A 600 s remote wait trips it, but it only means something on an idle reference machine. At load 55 it would fail for unrelated reasons, so I did not run it.

## Tests (regression)

- New `🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests/🏓️bounced-placement/🟦️.ts` has three tests: bounce cap aborts and goes local; a placed file is not interrupted; saturation memo window and gate behaviour.
- `📸️snapshot/🧪️tests/🤝️shared-generation/🟦️.ts` gains the `snapshotNamedInSyncV1` test: in sync, edited, absent on both sides, absent from the manifest only, excluded path, missing manifest.

## Verification (real runs, same machine at load ~55)

- `SEMIO_TEST_FILE_OFFLOAD=never repo test-file -- …/🏓️bounced-placement/🟦️.ts`: PASSED, 3 pass, 0 fail (after fixing one off-by-one in my fake stage emitter).
- `repo test-file -- …/🤝️shared-generation/🟦️.ts`: PASSED, 2 pass, 0 fail, including the new test.

Before and after on the same test file (`shared-generation`), offload mode `auto`:

| | Total | Remote step | Snapshot | Test |
|---|---|---|---|---|
| Before (old tool) | 806 s | 663 s | 121 s lock queue | 5.6 s |
| After, 1st run | 99.9 s | 10.7 s | 76 s lock queue | 2 s |
| After, 2nd run (saturation memo) | 74.9 s | 0 s (no attempt, `fleet-saturated`) | 61 s lock queue | 2.1 s |

Caveat: these are single samples under heavy load. The "before" run depends on the fleet state at the time and bounced 6 times, so the before and after totals are not a controlled comparison.

## Remaining overhead and follow-ups

- **Base-lock queue wait, 60 to 76 s.** Each advance rewrites and re-digests the 56 MB manifest (197k entries). Making `snapshot.base.manifest.*` incremental (append-only manifest with a periodic digest) would remove most of it.
- **Cold clones under the base lock.** Reader/writer locking is needed to move them outside.
- Existing lanes `repo`, `repo-2` to `repo-5` are warm. The pool only grows as concurrency needs it.
- The `repo` CLI runs a sealed, promoted implementation. Edits reach runs only after the next promotion, which the first run after my edits triggered, so the "before" samples above that ran earlier used the old code.

## Files changed

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧬️schema/🔣️.json`
- `…/🔬️checkout-test/🔌️client/🟦️.ts`
- `…/🔬️checkout-test/🚦️gate/🟦️.ts`
- `…/🔬️checkout-test/🧪️tests/🏓️bounced-placement/🟦️.ts` (new)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🌐️remote/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/⏩️advance/🟦️.ts`
- `…/📸️snapshot/🔣️.json`
- `…/📸️snapshot/🧪️tests/🤝️shared-generation/🟦️.ts`

Scratch (timestamp wrapper `ts.py` and timestamped run logs) is under `🗑️generated/latency-s/`.

---

# Follow-up (coordinator steps 1 to 3)

## 1. Existing suites against the new caps

`SEMIO_TEST_FILE_OFFLOAD=never repo test-file` over the whole checkout-test offload suite (all 9 files incl. the new one), the scheduler suite (6 files), the snapshot suite (shared-generation, lane-in-use, queue, notices, copy, orphans, overlay-direct, closure-roster, nextest-config), `🔬️test-file/🧪️tests/🌐️remote` and `🗂️suite-remote`, plus `🚉️land/🪟️overlay` tests, `📌️read/🔗️bound-generation` and `🏡️resident/👷️slice-worker-scope`: 25 of 30 files pass. All offload, queued-gate, need-and-wait, target-platform, scheduler-placement (except `cooldown`), shared-generation and lane-in-use tests pass.

The 5 failures are not caused by my changes:

| File | Failure | Why it is not mine |
|---|---|---|
| `🗓️scheduler/🧪️tests/🧊️cooldown` | `fleet load exposes only the optional physical available memory`: expected 0, got null | fleet-load memory shape; I never touched the scheduler |
| `📸️snapshot/🧪️tests/🟦️.ts` (25 of 46) and `🦀️root-config` | `Original process birth already received`; `inline` instead of `spawned` | thrown by `🏃️process/🟦️.ts` when the test runs nested inside a `repo test-file` process; my edits are in the lane/offload code |
| `🪨️heavy-cwd` | same class (`expect toBe`) | same |
| `📌️read/🔗️bound-generation` | root `node_modules` becomes a link, test expects a directory | `git diff` shows `landRelinkDependenciesV1` and its call in `landBindNestedDependenciesV1` are an uncommitted peer change that HEAD's test predates. I only added an optional `folders` argument to it (default behaviour unchanged) |
| `📸️snapshot/🧪️tests/🚪️gate/🟦️.ts` | `Snapshot checkout and script required` | not a test: it is an entry helper matched by my glob, I dropped it from the rerun |

I did not fix these: each belongs to a peer's in-flight work or to the nested-process harness.

## 2. Incremental manifest: measured, not built

The premise does not hold on this machine. Phase timings from `SEMIO_DIAGNOSTICS=timing` on real runs (load ~60), advance step:

| Phase | Time |
|---|---|
| `snapshot.base.manifest.load` | 0.2 to 0.5 s |
| `snapshot.base.manifest.write` | 0.5 to 1.7 s |
| `snapshot.base.manifest.digest` | 0.9 to 1.0 s |
| whole `snapshot.base.advance` | 3.1 to 6.6 s (12.5 s once, under peers) |

Standalone bun on the real 56 MB manifest: parse 0.18 s, stringify 0.16 s, write 0.26 s, sort 0.25 s, digest 0.23 s. That is about 1 to 3 s of a 60 to 190 s snapshot step, so an incremental manifest would remove under 3%.

Also, the sealed digest is one flat SHA-256 over all sorted rows; an incremental form equal to it is impossible without changing the digest definition (Rust worker, TypeScript, corpus and the Python model, plus every stored digest). I did not do that for a 1 to 3 s gain.

## 3. The real dominant cost: the dependency relink walk in lane refresh

Phase timing of `snapshot.lane.refresh`: 60.8 s, 98.5 s and 52.3 s in three runs, with `lane.manifest` 0.2 s and `lane.materialization` 0.5 to 7.5 s, so 50 to 97 s were unprofiled. They are the `defaultLink` step: `landLinkWorkspaceV1` ends in `landRelinkDependenciesV1`, which `readdir`s and `lstat`s every directory of the lane to find `node_modules` links. A read-only replica of that walk over lane `repo-5`: **155,234 directories, 108.2 s** (load 60), while only 336 directories hold a `package.json`. It runs on every refresh, inside the exclusive base lock, so every queued command pays it behind every other.

Fix:
- `landDependencyFoldersV1(paths)` (`🚉️land/🪟️overlay/🟦️.ts`) derives the candidate folders from the closure (root, every top folder, every folder with a `package.json`, none below an opaque segment).
- `landRelinkDependenciesV1`, `landBindNestedDependenciesV1` and `landLinkWorkspaceV1` take an optional `folders`; without it the full walk is unchanged.
- `refreshLaneV1` (`snapshot.lane.link` phase added) passes the folders from its manifest entries; `snapshotBindDependenciesV1` (`📌️read`, used by each resident slice worker) reads them from the lane manifest when it exists, else keeps the full walk.
- Permanent profile phases `land.link.dependencies`, `.manifest-folders`, `.inputs`, `.nested-dependencies`.

Measured on `repo-5`, same machine: walk over 341 candidate folders **0.54 s** (+0.6 s to list them from the 56 MB manifest in the probe; in the refresh the entries are already in memory). 108 s down to about 0.5 s.

Test: `🚉️land/🪟️overlay/🧪️tests/🟦️.ts` gains a differential test: the folder-limited relink repairs exactly what the full walk repairs (dangling link, missing root and package links, folder without live twin) and yields the same links on disk. It passes (3 of 3).

## 4. Cold-lane clones outside the base lock: not done

Not attempted. With the 50 to 100 s relink walk gone, the lock hold per command drops by about that much and the remaining holds are advance (3 to 7 s) and incremental refresh; a cold clone happens only once per lane, and the pool is now 20. Moving it out needs reader/writer semantics on a base tree that an advance mutates in place, and I could not validate that safely under this load.

## Re-measurement limits

The `repo` CLI refused to promote my snapshot-code edits (`The live tree has 20 change(s) that are not promoted ... running` the previous sealed implementation), so no end-to-end run could include the new relink path. The before and after numbers for step 3 therefore come from the real phase timings (before) and from running the new folder walk against the real lane and manifest (after). Once the implementation is promoted, `SEMIO_DIAGNOSTICS=timing repo test-file -- <file>` should show `snapshot.lane.refresh` drop from 52 to 98 s to a few seconds (the `snapshot.lane.link` phase will then appear).

Files added to the earlier list: `🚉️land/🪟️overlay/🟦️.ts`, `🚉️land/🪟️overlay/🧪️tests/🟦️.ts`, `📸️snapshot/⏩️advance/🟦️.ts` (link phase and folders), `📸️snapshot/🟦️.ts` (`link` port type), `📸️snapshot/📌️read/🟦️.ts`. Logs: `🗑️generated/latency-s/` (`suites.log`, `suites2.log`, `phase*.log`).

---

# Follow-up 2: the pre-existing failures, and the post-promotion re-measurement

## Fixed (all five files now pass under `repo test-file`)

1. **Nested process-birth and `inline` vs `spawned`** (`📸️snapshot/🧪️tests/🟦️.ts` 46/46, `🦀️root-config` 4/4, `🪨️heavy-cwd` 3/3).
   - Cause: `repo test-file` runs the test as a child of the admitted Script envelope, so the test process holds a real `SEMIO_SCRIPT_PROCESS_INVOCATION`. The launcher also leaks its worker marker `SEMIO_ADMITTED_SOURCE_FILE_OBSERVATION_V2=1` and the native executable into the test environment. `withSnapshotSourceFileReaderV1` (`🧮️digest/📁️files`) then takes that marker as "I am a launcher-owned command" and calls `receiveOrOpenScriptProcessInvocationV1`. In a test process that is a root birth, which a process may receive only once. The second capture in the same test file throws "Original process birth already received", and the capture falls back to `inline`.
   - Fix at the source of the leak: `SEMIO_ADMITTED_SOURCE_FILE_OBSERVATION_V2` is added to the `strip` list of the `repo test-file` policy (`🔬️test-file/🔣️.json`). The test environment is now hermetic with respect to the launcher's observation protocol, and tests that exercise the native reader set the marker themselves.
   - I first stripped `SEMIO_TOOL_SOURCE_SNAPSHOT` too, but the digest test compares it with the suite's `SEMIO_TEST_SNAPSHOT_WORKER` and would silently skip a branch, so I removed it again. Only the marker is stripped.
2. **Scheduler `cooldown`** (13/13). The test and its fixture `available-projection.json` describe an optional `availableMegabytes` on each fleet-load machine row that never existed in either the schema or the scheduler. Schema-first fix: `LoadRow.availableMegabytes` (optional, integer, minimum 0) added in `🏃️execution/🧬️schema/🌐️remote-execution.json`, and `fleetLoad()` projects `report.need.availableMegabytes` when present (the need record itself stays private, as the test requires).
3. **`bound-generation`** (4/4). Fixture updated to the relink semantics: a lane without a dependency folder, whose live twin is a link to a generation, is relinked to that generation (`link-live-generation`). A new case `live: "folder"` keeps the old behaviour, a real folder, when the live checkout holds a real `node_modules`. Fixture field `live` handled in the test.

Not caused by me and not changed: `📸️snapshot/🪟️copy/🧪️tests/🧬️native-clone.test.ts` "a declined native clone uses the ordinary fallback" (the wrapper at `SEMIO_TOOL_SOURCE_SNAPSHOT` is never invoked by the Darwin clone path; it fails independently of the strip, which no longer touches that variable). `⏩️advance/🧪️tests/batch-acquire.test.ts` reports "declares tests but ran none" because it is skipped without `SEMIO_NATIVE_COPY_TEST_REPO`. `🧮️digest/🧪️tests` spawns a nested `repo` that waited over 16 minutes for the graph service (fleet load), so I stopped it and did not get a verdict.

## Re-measurement after the promotion (`SEMIO_DIAGNOSTICS=timing`, load ~55)

The promotion landed (`Promoted the sealed snapshot ... of 🚪️entry` and `⚙️runtime`). Same probe, `shared-generation` test:

| Phase | Before (3 runs) | After |
|---|---|---|
| `snapshot.lane.link` | not profiled; 50 to 97 s inside the refresh | 3.5 s |
| `snapshot.lane.refresh` | 60.8 s, 98.5 s, 52.3 s | 13.6 s |
| `snapshot.lane.materialization` | 0.5 to 7.5 s | 8.9 s (8192-entry budget) |
| `snapshot.base.advance` | 3.1 to 12.5 s | 0.6 s |
| whole `repo test-file` of three files | 100 to 806 s for one file | 24.5 s for three |

The remaining refresh cost is the lane materialization check (8.9 s, `materializationBudget` 8192 entries) and the 3.5 s link step.

Files added to the list: `🔬️test-file/🔣️.json`, `🏃️execution/🧬️schema/🌐️remote-execution.json`, `🗓️scheduler/🟦️.ts`, `📸️snapshot/📌️read/🔗️bound-generation/🧪️tests/🟦️.ts` and `🔣️.json`. Logs: `🗑️generated/latency-s/fix1.log`, `fix2.log`, `fix3.log`.

---

# Follow-up 3: a new live directory missing from the snapshot (worker-v, `./⚛️replace/🟦️.ts`)

## Cause

`🔨️modules/🏃️process/📦️artifacts/📤️publication/⚛️replace/` exists in the live tree (created 15:19:57) and is in the base manifest and in most lanes now; lanes `repo` and `repo-6` had not been refreshed yet. The defect is in the journal-driven advance (`snapshotAdvanceV1`, `📸️snapshot/⏩️advance/🟦️.ts`), not in my earlier changes:

- The advance loop handled a journal path that is a directory this way: if the manifest already knows it, do a full verification; **otherwise `pending.delete(path); continue`**. A directory that appears and is named by the journal only as a directory (a replicated move or copy of a whole folder) was therefore dropped with none of its files, and nothing re-listed it until the next full verification (`fullVerifySeconds`, 1800 s). Every test that imports from it fails inside the snapshot.
- The reported suspects are cleared: the folder-limited relink (`landRelinkDependenciesV1(folders)`) only repairs `node_modules` links and never removes or skips directories; the shared-generation reuse only shares a peer generation, which was built by this same loop; the full-listing walk (`snapshotCaptureV1`) enumerates directories correctly.

## Fix

In the journal batch loop, a directory path the manifest does not know is now walked (`snapshotWalkDirectoryV1`, with the closure's own admission and descent rules, so `target`, `node_modules` and heavy members stay out) and every admitted file below it joins the same batch. The paths are first appended to the advance's intent file, so a crash mid-advance rolls them back like the journal's own paths.

## Test

New test in `📸️snapshot/⏩️advance/🧪️tests/🟦️.ts`: a warm lane, then a new directory with nested files that the journal names only as the directory, then a nested directory containing excluded folders, then a plain file event. Each time the next acquire must hold the files in the lane and have a digest equal to the independent Python oracle; excluded folders must not appear. I verified it fails without the fix (44 pass, 1 fail) and passes with it (the whole advance suite and shared-generation pass).

## Caveats

I could not read the replica journal segments to confirm that worker-v's run was a directory-only event, because searching the store timed out. The mechanism fits every symptom (directory in live and base, files missing from a lane at an older generation), and it is a real defect either way. Lanes that lag by a generation simply refresh on the next acquire.