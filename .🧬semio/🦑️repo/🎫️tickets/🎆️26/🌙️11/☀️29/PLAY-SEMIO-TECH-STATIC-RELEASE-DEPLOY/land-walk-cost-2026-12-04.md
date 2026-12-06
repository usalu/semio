# Land walk cost (2026-12-04)

Paths are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/` ("land/") unless stated. Nothing was run; read-only analysis.

## 1. What "Checking N staged base(s)" does

- The notice is `land/🧭️flow/🟦️.ts:85` (`progress.bases`, text `land/📖️texts/🔣️.json:102`). It is only a banner printed BEFORE the base check, the claim lines (`:89`), the health wait (`:90`, up to 120 s: "waiting up to 120 s for the tree to check clean") and the overlay slot (`:98`). The next notice is "Building the scratch overlay" (`:99`). So the time attributed to "Checking" is whatever runs until the next printed line, or, as in `land1.log`, the silent time after "Building the scratch overlay" (`:101`, `landBuildOverlayV1`), which ended with "Cancelled".
- The base check itself is O(N): `landSettleBasesV1` (`🧭️flow/🟦️.ts:38`) calls `landBaseProblemsV1` (`🟦️.ts:236-247`), which does one `liveHash` per staged entry (`🟦️.ts:144-146`: `statSync` + `readFileSync` of that one file). It never walks the tree. Ranked fix 1 (hash only the staged paths) is already the behaviour. Same for the recheck (`🔁️recheck/🟦️.ts:68`).
- The real cost is the overlay build. `repo land` passes no `update` port, so `landBuildOverlayV1` (`🪟️overlay/🟦️.ts:210-242`) uses `landUpdateTreeV1` (`:84-103`) for every top folder (`:226,231`). That is a deep walk: `readdirSync` + `lstatSync` on both sides of every file under `🧰️framework` and `.storybook` (`policy 🔣️.json:32`), about 95 thousand files (`🧬️schema/🔣️.json:124`). `land` has no change journal at all: the journal is only used by `repo stage` (`🎭️stage-run/🟦️.ts:99-107`). On a replicated tree whose mtimes the daemon rewrites, every mismatching file is also deleted and cloned again (`:99-101`).
- A staged path under a linked top folder (`.🧬semio`, `🌎️hub`, `✏️s`, or any `.rs` file, `:211-214`) adds that whole folder to `top` and clones/walks it too (`:212-215,228`). `✏️s` holds about 290 Cargo workspaces. This is the likely reason an 11-file stage costs minutes: check `stage.json` for such paths.
- Cold rebuild after any interruption: `:218` removes the marker `.land-overlay` at the start of a warm build and `:241` writes it only at the end. A cancelled, killed or failed build (`land1.log`: "Cancelled") leaves no marker, so the next run takes the cold branch: `landRemoveOverlayV1` (rm -rf, `:221`) then `cp -cR` of every root (`:58`). That is hundreds of thousands of syscalls: I/O wait with 9 to 13 s CPU, main thread in openat/stat/read.

## 2. Why the journal does not confirm

- Source: the resident change journal service (`🏡️resident/📜️journal/🟦️.ts:257-260`, client `🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/🧭️client/🟦️.ts`), backend fsevents/inotify/rdcw (`🏡️resident/📜️journal/🟦️.ts:105`). Not the replica daemon: replicated writes arrive through the same watcher and are just more events.
- Fence: the client writes a fence file and waits for its record (`🧭️client:68-85`). Timeout `fenceTimeoutMilliseconds` = 1500 ms (`📜️changes/🧬️schema/🔣️.json:57`), polled every 1 ms. The refusal is `fence-timeout` (text `🎭️stage-run/📖️texts/🔣️.json:226`). With fseventsd at 6.4 GiB and 50+ machines replicating, 1.5 s is too short; the fallback (a full walk, `34-74 s` in `stage-lock*.log`, plus `stagePlanSyncV1` `🎭️stage-run/🔁️change-sync/🟦️.ts:116-131`) is about 20 to 50 times the cost of the wait. Disproportionate.
- Feedback loop: the retain policy exists because a whole clone/removal writes one event per file that fseventsd never gives back (`🧬️schema/🔣️.json:124`). Every cold rebuild after an interruption (section 1) therefore feeds the lag that causes the next fence timeout.
- "No valid sync record" (`sync.reason.manifest`, `🎭️stage-run/📖️texts/🔣️.json:174`): `repo stage` deletes the manifest before it syncs (`🎭️stage-run/🟦️.ts:107`) and rewrites it only after a complete sync (`:119`). A killed run (SIGKILL by the memory warden is in `stage-lock.log`), a cancelled run or a failed gate-less lock run loses the record, so the next run walks (`🔁️change-sync/🟦️.ts:123-124`). The record is per overlay (`.sync.json` next to it), so it does survive between stages of the same stage directory; it does not survive interruptions. Also aged out after 21600 s (`🔁️change-sync/🧬️schema/🔣️.json:10`).

## 3. Ranked fixes (corrected by the evidence)

1. Keep the overlay warm across interrupted builds (contained, implemented in the generator): do not drop the marker for a warm build (`🪟️overlay/🟦️.ts:218`, and exclude it from the removal loop at `:219`, which would delete it anyway). The in-place update is idempotent and handles partial trees, so only a cold build that died stays cold.
2. Keep the sync manifest across interrupted journal runs (contained, in the generator): `stageKeepSyncManifestV1` keeps cursor and age and unions the staged paths (`🎭️stage-run/🟦️.ts:107`).
3. Raise `fenceTimeoutMilliseconds` from 1500 to 15000 (data only, in the generator). Measure the fence latency under load before going higher; a bounded retry is the next step if it still times out.
4. Not contained, follow-up tickets: (a) give `repo land` the journal-driven update that `repo stage` has (`stagePlanSyncV1` + `stageSyncRowsV1`) or, without a journal, the bounded walk of only the directories whose mtime changed since the last sync record (record the walk time in the sync record; a directory mtime changes when entries are added, removed or renamed, and file content changes are caught by the journal or the staged-path check); (b) do not clone a whole linked top folder (`.🧬semio`, `✏️s`) because one file is staged: write the staged files only; (c) progress and cancellation: `landUpdateTreeV1` checks the signal only per directory (`:87`) and prints nothing; add a notice every N directories and a signal check per file.
5. Base check (original fix 1): already O(N); no change.

## 4. Generator

`land-walk-stage.py` (ticket folder) builds stage `🗑️generated/k` with `repo land checkout` plus asserted single-match edits; `--dry` reads the live tree, builds in memory and verifies (python oracles run under `python -I`, brackets balanced against the original, paths under 256). Dry run: ok, 12 files.

Files: `🪟️overlay/🟦️.ts`, `🎭️stage-run/🟦️.ts`, `🎭️stage-run/🔁️change-sync/🟦️.ts`, both land/change-sync schemas, the journal schema, tests `♻️overlay-update/🟦️.ts` and `🎭️stage-run/🔁️change-sync/🧪️tests/🟦️.ts`, and four new language-agnostic fixtures and Python oracles (`🔣️overlay-marker.json`, `🐍️overlay-marker.py`, `sync-retention.json`, `🐍️sync-retention.py`).

Limits: no third-party library can validate these rules (they are lifecycle rules of our own overlay), so the independent implementation is the Python oracle. The TS tests were desk-checked only. The existing test at `land/🧪️tests/🟦️.ts:627` (retained overlay) is unaffected: it only builds to completion.

## Stopped at PAUSE (2026-12-04)

Stage `🗑️generated/k` rebuilt from `land-walk-stage.py` (dry ok, 12 files; three test type casts fixed in the generator). `repo stage typecheck`: passed (34 files, 0 errors). `repo stage test`: not finished, interrupted by PAUSE; last run had 1 failure that this stage causes: `🎭️stage-run/🧪️tests/🟦️.ts:213` ("a warm run applies only the rows of the journal ...") still expects a full walk after an interrupted refresh, but the stage now keeps the sync manifest, so that assertion needs updating (not yet changed). No land was started; no rollback point.

## 5. Journal-driven refresh for `repo land` (stage m)

Generator: `land-walk-journal-stage.py` (stage `🗑️generated/j`, applies on top of k: it reads k's output, or k's landed tree, and refuses a real build while k is not live). `--dry`: ok, 14 files.

Design (land/🪟️overlay/🔄️refresh/🟦️.ts, policy in its `🧬️schema/🔣️.json`):
- `repo land` now plans like `repo stage` (`stagePlanSyncV1`): journal rows since the record, the paths the last landing staged, and per top folder `stageSyncRowsV1`; a top folder the record does not vouch for (new, absent, partially cloned) and every run the journal cannot vouch for is walked with `landUpdateTreeV1`.
- Journal-excluded files and folders inside the cloned roots (the land overlay copies them, the journal never reports them) are found by listing folders only (`landExcludedPathsV1`, no stat of a file), re-synced deep, and recorded in the manifest (`excluded`, new optional property) so a removal is noticed too.
- The record survives interruptions (k) and shrinks to the top folders still present before the first sync, so a half-cloned folder is never trusted; `overlay.build` reports each finished top folder through the new `synced` port.
- Progress: a notice every 1000 folders of a walk (`progress.refresh.walk`) and per refresh (en/de texts); `landUpdateTreeV1` now honours cancellation before every entry, the row replay before every row.
- Wiring: `landFleetPortsV1` passes the resident journal; without a `journal` port the flow keeps the old walk silently.
- A dir-mtime bounded walk was rejected: an in-place write changes no folder time, so it cannot equal the full walk.

Proof: `🪟️overlay/🔄️refresh/🧪️tests/🟦️.ts` replays six fixture scenarios (write, add, delete, file and folder rename, folder removal, unreported excluded folders including a new one in a new folder, reverted staged files, interruption inside the rows and inside a folder rename) on real folders. Every refreshed overlay is compared with `landUpdateTreeV1` on a fresh clone (Python tree digest), with the live files, and with the independent Python model `🐍️refresh-model.py` (which also replays an interrupted-then-resumed refresh). The interrupted run must leave the old cursor and the next run must be a journal run. The Python model agrees on all scenarios in the dry run; the TypeScript test is desk-checked only.

Gate writes (closes the former gap 1). Gates read (`🔬️gates/🟦️.ts`): debug-lines, limits, dangling-imports and the suite law only read the overlay. The type check writes its build cache under the cache directory of `typecheckCacheDirectoryV1`, outside the overlay (`:137`). The tests run `repo test-file` per file with the overlay as working folder (`:226-267`) and the Rust gate runs `cargo check` in the overlay (`:164-169`): both execute arbitrary code, so what they write below the cloned roots cannot be declared (option a is not enforceable) and a write ledger does not exist in the runner (option b as a ledger). Chosen: option b as a post-gate listing, with option c as the fallback, because it is exact whatever the code does:
- After the gates, in the `finally` of the landing, `landRecordGateWritesV1` lists the synced top folders of the overlay once (readdir plus lstat, no read of the live tree, no copy) and records every path whose change time is not before the start of the gates minus 2 s as `dirty` in the manifest. The change time cannot be set back by a program (a test that restores a modification time is still caught), and a folder entry that was created, removed or renamed shows as a changed folder.
- The next refresh re-judges every dirty path against the live tree (`stageSyncRowsV1`: a folder as members, a file as a file), so a written file is restored, a created one removed, a deleted one cloned again.
- The manifest is `open` from the sync until that listing is recorded. A run that dies or is killed in the gates leaves an open manifest, which no run trusts (it is removed and the overlay is walked). A failing listing or more than 20000 dirty paths (a cargo `target` folder) also removes the manifest: the overlay is cold in effect.
- Cost: one one-sided lstat pass over the roots per landing, in the already hot overlay, instead of a two-sided walk with copies. This is the price of a structural guarantee; it replaces the 6 h exposure.
- Proof: two more fixture scenarios (a gate writes a file in place, creates a file in a new folder and deletes one; a gate writes into an unreported folder while the refresh is interrupted). The Python model also runs blind (without the dirty paths) in the dry run and must disagree on exactly those scenarios, so the scenario is not vacuous. The TypeScript test additionally writes with a faked old modification time (change time still catches it), checks the recorded paths, an open manifest, and a cancelled listing.

Declared gaps (not hidden):
1. (closed, see above)
2. A folder the journal never reports that appears and vanishes while a full walk runs is only repaired by the aged resync.
3. The Rust root refresh (`landLinkRustRootV1`) still walks with `landUpdateTreeV1`; unchanged.


## Landed (2026-12-05)

Stage `k` landed, 13 files, rollback point `k-20261205T081802-02e7db`. Gates: debug-lines, dangling-imports, limits, typecheck, suite-law, tests passed; rust and bench skipped. The step 7 test now asserts no full walk, overlay equal to live plus stage, and a row changed during the interruption picked up.

## Landed: step 8 (2026-12-05)

Stage `j` landed, 14 files, rollback point `j-20261205T093447-dd1135`. Gates: typecheck, suite-law, tests, limits passed; rust and bench skipped. The gate test expects the parent folder of a deleted file in the dirty list.
