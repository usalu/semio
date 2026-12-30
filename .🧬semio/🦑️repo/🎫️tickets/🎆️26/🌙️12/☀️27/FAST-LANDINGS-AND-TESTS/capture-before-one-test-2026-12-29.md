# Capture before one test (29 December 2026, read only)

`B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`. Times in the text are local (CET), times in the table are UTC as in the run ids. Nothing was built, run or edited.

## Summary

1. The capture is the whole checkout (about 219 800 files), runs before the test command exists, and an offloaded file does not use it.
2. The "files kept changing while they were read" line is false in the common case: it counts what round 1 copied.
3. What made the two runs hang is not churn: a full capture that its caller kills leaves the shared base unusable, and the next one clones all files again (about 5 minutes, without a line).

## 1. What is captured, who uses it

Read:
- `test-file` is a `root` command (`B/📸️snapshot/🔣️.json` `commands`). Captured: `roots` (`🧰️framework`, `🌎️hub`, `.storybook`, `🏢️semio-tech`, `🧪️tests`), the Rust roots `✏️s`, root files and Cargo/nextest configuration, without heavy members, `node_modules`, `target`, caches. Not the test's closure.
- Two copies: the shared base lane `main` (one writer at a time, others queue), then a copy-on-write lane per command.
- Order: front door → capacity admission → capture → child process on the lane → `test-file` command → resolve and route files → `createTestFileRemoteV1` (the offer). The offer therefore comes after the capture (`B/🚪️door/🏃️main`, `B/📸️snapshot/🚪️door`, `B/🔬️test-file/⌨️command`).
- The offload request holds the file, its digest, the replica cut, language, budget and tool sources (`🔬️checkout-test/🔌️client`). It holds no snapshot digest and ships no snapshot; the worker runs the file in its own replica once that covers the cut.

Inferred: a file that goes to a worker needs no local capture. "Result is bound to source snapshot …" says nothing about the worker's run.

## 2. Behaviour under change

Read:
- Full capture (`snapshotCaptureV1`): at most 4 rounds, 250 ms apart. Round 1 lists everything and copies what differs; later rounds look only at what the round before copied. A file is retried 3 times while it moves. Nothing starts over because of changed files.
- `ports.wait({reason:"file-churn",count:todo.length})` runs after every round that copied anything, round 1 included.
- Journal path (`snapshotAdvanceV1`): same bounds; the line only for files still unstable at the end.
- Full instead of incremental when: no usable feed and the last full check is older than 1800 s, the previous advance was killed (`state.updating`), no base, a fresh run is asked, or the set of roots changed.
- Start-over cases: a file/folder swap or a new Cargo root (recursive `fresh` advance); `settleModuleCutV1` takes a new cut every 2 s while a module of the build library or graph was written within 1.5 s or an import is missing, up to 120 s. That scope is the tool itself, not the test.
- A full advance writes the stub manifest `{open:true,entries:{}}` before it changes files and keeps no backup (the backup is taken only on the incremental path). After a kill, `packed.size` is 0, so `established` is false: the base folder is removed and all files are cloned from another lane, then listed and compared again.
- `clonefile` of the folder is a synchronous FFI call (`🪟️copy`). It blocks the event loop, so the 30 s heartbeat "still cloning" cannot fire. Listing and comparing afterwards print nothing for a terminal.

Measured:
- No `output.log` in the run folder contains `still cloning`.
- Run `…22045-tbf1sa`: one line `Cloning 219489 … into lane main`, then nothing until it was ended (290 s).
- The next run (`…26598-ttxt9g`, 06:04:48) queued behind it, then printed `Cloning 219631 … into lane main` and `281 files … 308 s`; the base state says that advance was verified at 06:13:44, about 320 s after run 2 ended.
- `…15845-af9sjs` also reported 281 files with the same first file.

Inferred: run 1 was ended by its caller during a full capture; that left the stub, so run 2 cloned everything; run 2 was ended too, so the next one cloned again. 281 is what had landed since the base was last advanced, not files moving.

## 3. Cost without this failure (measured, `output.log`; runs that completed their capture)

| Started (UTC) | Command | Files | Copied | Rounds | Seconds | "kept changing" line | Queued | Reclone |
|---|---|---|---|---|---|---|---|---|
| 02:58:29 | test-file | 219631 | 122 | 2 | 182.97 | 122 at 86 s | no | no |
| 00:54:20 | test-file | 219601 | 11 | 3 | 60.85 | none | no | no |
| 00:47:42 | test-file | 219594 | 97 | 2 | 138.6 | 97 at 71 s | no | no |
| 00:08:03 | test-file | 219582 | 321 | 2 | 123.03 | 321 at 64 s | no | no |
| 23:06:00 | test-file | 219526 | 69 | 2 | 81.26 | 69 at 50 s | no | no |
| 22:10:22 | test-file | 219504 | 69 | 2 | 71.29 | none | yes | no |
| 22:09:52 | test-file | 219496 | 57 | 2 | 94.72 | 1180 at 9 s | yes | no |
| 21:55:19 | test-file | 219492 | 219492 | 2 | 175.31 | none | yes | yes |
| 21:54:32 | test-file | 219489 | 475 | 2 | 106.85 | 99 at 8 s | yes | no |
| 21:54:05 | test-file | 219489 | 75 | 2 | 77.96 | none | no | no |
| 21:41:14 | test-file | 219461 | 4 | 3 | 13.15 | none | no | no |
| 21:39:05 | test-file | 219457 | 383 | 2 | 96.57 | 383 at 62 s | no | no |
| 20:30:48 | typecheck | 219305 | 0 | 3 | 35.94 | none | no | no |

In six rows the number in the line equals the number copied, which confirms the reading of the message. Receipts on disk show `witness: scan` (the whole tree is listed in round 1), with about 1600 pending journal paths.

## 4. Smallest right changes (nothing built)

| # | Change | What the promise loses |
|---|---|---|
| 1 | Keep a closed backup of the manifest on the full path too (a clonefile, as the incremental path does) and resume from it after a kill. Entries are still compared with the live tree and checked on disk. | Nothing. Ends the reclone loop for every command. |
| 2 | `test-file` with offload `always` or `--remote-only`: offer to the worker before the capture; capture only if a file comes back to run here. | For worker rows nothing, they never used the snapshot. The front door needs the routing before the capture, and a run with mixed rows no longer has one local state for the whole command; say per row where it ran and on which cut. Lose the local drift verdict for worker rows. |
| 3 | Report `file-churn` only from round 2 (or only unsettled files). | Nothing. |
| 4 | Clone off the event loop (child `cp -cR` or a worker), and print the phase (clone, list, compare). | Nothing. |
| 5 | Capture only the import closure and member folder of the test (`snapshotScopeOfOperationV1` computes it). | Real loss: files read at run time and not imported are missing or come from the live tree; the result is no longer bound to one state. Not advised. |
| 6 | "Reread only the changed files". | Already so. |

Recommendation: 1 first (it is the cause of both hangs), then 2 (it answers the case asked: 1.3 s instead of a capture), then 3 and 4.

Not checked: why the feed is so often unusable (a new feed session began at 06:02:49, which forces a scan), the duration of `clonefile` alone, and `--source` options of `repo run`.

## 5. Built: `capture-survives-a-kill-stage` (changes 1 and 3; nothing run)

Generator `capture-survives-a-kill.py` (builds from the live texts, stops if a text moved; rerun it if live changed), parse check `capture-survives-a-kill-parse.py` (14 files, all parse).

- A killed full capture: beside the lane, `<lane>.resume.base.json` (entries at the start) and `<lane>.resume.jsonl` (what is about to change, then what the lane holds). The open manifest stub names the list by a token. Torn, foreign or wrong lane folder: full capture. Files that were about to change and copy leftovers are removed first. The advance no longer replaces a resumable stub.
- Wait line: round 1 says "files copied", only later rounds say churn.
- Late clones: every clone (also the entry-wise `cp`) grows under `.<lane>.cloning-<pid>-<random>` beside the target and only its owner, still holding the lease, renames it. Hidden names are no lane and no donor. Leftovers of dead owners go with the next clone of that lane and with the pruning of both lane stores, never through a link. Windows copies in process and is unchanged. A leftover of a cancelled but still living process stays until that process ends. Three tests: killed owner, cancellation (late finish through the clone port), sweep.
- `clonefile` runs in its own process: the heartbeat speaks and a cancellation answers at once. The lane removal before it is asynchronous too.

Files (below `B/📸️snapshot/`): `🟦️.ts`, `⏩️advance/🟦️.ts`, `🪟️copy/🟦️.ts`, `🪨️lane-store/🟦️.ts`, `🧹️lanes/🟦️.ts`, `🎚️convergence/🧬️schema/🔣️.json`, `📖️texts/🔣️.json`; new: `🪟️copy/🧩️scratch/🟦️.ts`, `🧾️resume/{🟦️.ts, 🧬️schema/🔣️.json, 🧪️tests/{🟦️.ts, 💀️killed.ts, 🔣️.json, 🐍️.py}}`.

To run before landing:
1. `repo stage test ~/.local/share/semio/capture-survives-a-kill-stage --language=en -- <B>/📸️snapshot/🧾️resume/🧪️tests/🟦️.ts <B>/📸️snapshot/🧪️tests/🟦️.ts <B>/📸️snapshot/⏩️advance/🧪️tests/🟦️.ts <B>/📸️snapshot/🪟️copy/🧪️tests/🟦️.ts <B>/📸️snapshot/⏱️heartbeat/🧪️tests/🟦️.ts <B>/📸️snapshot/🎚️convergence/🧪️tests/🟦️.ts` (check the list against `banned-tests.md` first)
2. `node --max-old-space-size=8192 T/type-check-stage.ts capture-survives-a-kill-stage`

Landing order: `graph-refresh-reached-stage` also changes `📸️snapshot/🟦️.ts`, `collect-source-snapshots-stage` also `🪨️lane-store/🟦️.ts` (other lines in both). Whoever lands second rebases; this stage by rerunning its generator.

Not covered: a kill during the folder clone itself still means cloning again (the clone is all or nothing); the incremental advance keeps its own recovery.

## 6. Built: `capture-looks-itself-stage` (after the capture stage and the queue stage; nothing run)

Built as if `git fsmonitor` loses events (being measured by lean-builds). Generator `capture-looks-itself.py` (on top of the predecessor's tree), parse check `capture-looks-itself-parse.py` (13 files, all parse).

**The clock.** The base state has `listedAtMs`: when the last full listing began. Only a full listing writes it. Older than `fullVerifySeconds` (1800 s) means a full listing, feed or not. A full listing compares size, time of last write and inode as before, and copies again every file whose change time is at or after the previous listing (2 s margin). Times of change cannot be set back. The first listing after landing has no predecessor and compares identities only.

**Readers of `verifiedAtMs`:**

| Place (live) | Reads now |
|---|---|
| `⏩️advance` 31, shared generation | `listedAtMs`: no shared answer when a listing is due |
| `⏩️advance` 266, full or not | `listedAtMs`, no longer only without a feed |
| `⏩️advance` 290, after a full listing | writes `listedAtMs` = its start |
| `⏩️advance` 387 and 391, feed advance | nothing: they keep `listedAtMs` |
| `⏩️advance` 505 and 532 | unchanged: `verifiedAtMs` of `<lane>.lane.json` is when the lane was compared with the base, not with the live tree |
| `🧰️tool-setup` receipts | unrelated field of the same name |

**At the moment of use** (root mode, command names files): `snapshotNeededV1` (`🔎️look/🟦️.ts`, the one function to replace by lean-builds' join) gives the named files, `landClosureV1` from the live tree, for a test every file of its member (live or lane) and `verdictReuseSetupV1`. Bytes are compared. What differs is copied into the base whatever its identity says, the lane follows, the receipt lists it (`corrected`), and it is looked at once more: still different means `consistent: false`.

**Receipt:** `listingAgeSeconds` and `corrected`, each with one English and one German line. Nothing refuses a proof by age yet.

**Cost** (read and measured; no pure listing time exists in the logs):
- The one receipt on disk `via: listing` took 182.97 s (219 631 files, 04:03). `journal` with `witness: scan` (whole tree looked at): 94.72 s and 77.96 s. Captures tonight: 36 to 183 s.
- Added: one `lstat` per file for the change times (219 000; not measured, expect seconds).
- How often: at most once per 30 minutes of use, so at most 48 a day, and only when a command asks. Where the feed was unusable it happens at this rate already; where it worked it is new.
- The listing holds the base lock. That waiters would give up on it is solved by `queue-waits-for-a-living-capture-stage`, which lands first (below).

**Not covered:** digest mode (`run`, `run-many`) has no look, only the clock. Without a fleet store every capture lists all, compares no change times, and reports age 0. Commands that name no file (project tests, `cargo`) rely on the clock alone.

Files (below `B/📸️snapshot/`): `🟦️.ts`, `⏩️advance/🟦️.ts`, `📖️texts/🔣️.json`, `🧬️schema/🔣️.json`; new `🔎️look/{🟦️.ts, ⏱️due/🟦️.ts, 🧪️tests/{🟦️.ts, rules.test.ts, 🔣️.json, 🐍️.py}}`; changed laws `⏩️advance/🧪️tests/📡️feed.test.ts` (it said a feed replaces the full check) and `🧪️tests/🤝️shared-generation/{🟦️.ts, 🔣️.json}`.

To run before landing:
1. Red on live: copy `🔎️look/🧪️tests/🟦️.ts` alone into a scratch stage; all four cases must fail by what they see.
2. `repo stage test ~/.local/share/semio/capture-looks-itself-stage --language=en -- <B>/📸️snapshot/🔎️look/🧪️tests/🟦️.ts <B>/📸️snapshot/🔎️look/🧪️tests/rules.test.ts <B>/📸️snapshot/⏩️advance/🧪️tests/🟦️.ts <B>/📸️snapshot/⏩️advance/🧪️tests/📡️feed.test.ts <B>/📸️snapshot/🧪️tests/🟦️.ts <B>/📸️snapshot/🧪️tests/🤝️shared-generation/🟦️.ts <B>/📸️snapshot/🧪️tests/🎚️notices/🟦️.ts` (with the predecessor's tree; check `banned-tests.md` first)
3. `node --max-old-space-size=8192 T/type-check-stage.ts capture-looks-itself-stage`

### The queue: `queue-waits-for-a-living-capture-stage` (before the above, after `capture-survives-a-kill-stage`)

**Today on live** (read): `snapshotWithBaseLockV1` (`⏩️advance/🟦️.ts`) throws `snapshot-base-lock-busy` 120 s (`incremental.lockWaitSeconds`) after arrival, whatever the holder does; `snapshotBaseReadersDrainV1` the same. `snapshotPrepareRunV1` (`🟦️.ts`, second `catch`) prints "The source snapshot could not be taken (snapshot-base-lock-busy); the command runs on the live tree." and returns `inline`: the same command goes on in the same process on the live tree. No mark: no receipt, no snapshot variable, the exit status is the command's own. Only the missing "Result is bound to source snapshot" line tells.

**Measured:** `20261229T050448524Z-26598-ttxt9g` (`repo typecheck`) printed that after 116 s, ran on the live tree and finished with exit 0.

**Now:** the holder writes `main.beat` on every sign of progress (progress, round, phase, reader drain, and while its clone runs); the resume list counts too. A waiter gives up after 300 s without a sign or after 3600 s in all; a dead holder's lease is taken over. Readers that still copy are waited for up to 3600 s (a dead one, or one older than 1800 s, is void as before). A `root` command (`test`, `test-file`, `typecheck`, `cargo`: exactly the verdict commands of the policy) that gives up refuses with a line in both languages and exit status 2. The wait line no longer promises the live tree; it appears every 5 s as before.

**Left as it is, for you to decide:** (a) `run` and `run-many` (digest mode) still go on: they run on the live tree anyway, the snapshot only plans. (b) A command started inside a heavy member is digest mode by design, so it runs live. (c) Other capture failures: decided, see "Never unmarked" below.

Generator `queue-waits-for-a-living-capture.py`, parse check `…-parse.py` (18 files, all parse). Files below `B/📸️snapshot/`: `🟦️.ts`, `⏩️advance/🟦️.ts`, `🔣️.json`, `🧬️schema/🔣️.json`, `📖️texts/🔣️.json`, `⏩️advance/🧪️tests/🟦️.ts`; new `⏳️queue-wait/{🟦️.ts, 🧪️tests/{🟦️.ts, rules.test.ts, 🔣️.json, 🐍️.py}}`.

To run: red on live, `⏳️queue-wait/🧪️tests/🟦️.ts` alone in a scratch stage (the long holder and the refusal must fail); then on the stage that file, `rules.test.ts`, `⏩️advance/🧪️tests/🟦️.ts`, `🧪️tests/🟦️.ts`, `🧪️tests/🎟️queue/🟦️.ts`, `🧪️tests/🤝️shared-generation/🟦️.ts`, and `type-check-stage.ts`.

#### Never unmarked (decided 29 December; split in two)

No field for this existed in the run record or the receipt (a live run has no receipt).

**In `queue-waits-for-a-living-capture-stage`** (no Rust, nothing in `run.json`; 18 files, all parse):
- Mark: `live-tree.json` beside `run.json`, `{reason, detail?}` with reason `capture-failed`, `capture-off`, `no-base`, `heavy-member` or `digest`. The installed launcher leaves it alone.
- Last line for `test`, `test-file`, `typecheck`, `cargo`, English and German: the result is not bound to one consistent state and does not count as proof. The launcher's own "Run … ended" lines follow it. The exit status stays the command's.
- `SEMIO_SOURCE_SNAPSHOT_MODE=off` is marked with its own reason (`🚪️door/🏃️main`). A staged overlay is not.
- New: `📸️snapshot/🌳️live-tree/{🟦️.ts, 🧪️tests/{🟦️.ts, rules.test.ts, 🔣️.json, 🐍️.py}}`; changed besides the queue files: `📸️snapshot/🚪️door/🟦️.ts`, `🏗️build/🚪️door/🏃️main/🟦️.ts`. Generator part `queue-live-tree-part.py`.
- To run also: `🌳️live-tree/🧪️tests/🟦️.ts` (its first case red on live) and `rules.test.ts`.

**`run-record-names-the-live-tree-stage`** (after it; written only, **not for 18:00**: native change): every finisher copies the note into `liveTree` of `run.json`; schema, TypeScript, Rust, test `📜️run-record/🧪️tests/🌳️live-tree/🟦️.ts`. Generator `run-record-names-the-live-tree.py`. Until a rebuilt launcher is out, only `live-tree.json` carries the mark.

`capture-looks-itself-stage` comes after the first of the two, not after the second.

#### A green run of this morning that proves nothing

`20261229T050448524Z-26598-ttxt9g`: `repo typecheck --language en` on the surface-menu files of the renderer (`Interpreter/🖱️surface-menu/review.ts` …), started 29 December 06:04:48, finished 06:26:04, exit 0, after "snapshot-base-lock-busy; the command runs on the live tree". Its owner should be asked to repeat it.
