# 🛰️ Replication of g1-m14: why the check never completes (read-only, 2026-12-23 17:15 CET)

Paths below are under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/`. `~/Library/Logs/semio-fleet-replica.log` is in UTC (CET = UTC+1).

## 1. What "trust lost, kind journal" and verifiedMs mean
Facts:
- Trust is only a statement to readers: may they believe the replica manifest without checking it against the tree (`🔏️trust/🟦️.ts:18,62-70`, twin `🦀️.rs`). The publish and apply code never reads it.
- A failure of class "manifest" sets `lostMs`/`lostKind` (the kind is the failure key head) (`🔏️trust/🟦️.ts:80-99`; fed by `🔁️replica/🏃️daemon/🛡️fleet/🦀️.rs:186-190`).
- The Rust daemon sets `verifiedMs` only through `fleet.walked(started)` (`🛡️fleet/🦀️.rs:194`, `🏃️daemon/🦀️.rs:563`): a complete tree walk that was uninterrupted, not held by the delete breaker, published 0 and deleted 0, watcher observing, no pending edit, queue empty, nothing capped or pending, no read fault, sync complete (`🏃️daemon/🦀️.rs:215`).
- `verifiedMs` is null: no walk has qualified since this daemon started (10:34). The 11:32 loss is not the cause.
- `health.sweep {state:"verifying"}` is not a verification pass. It is the heartbeat written during a long loop turn (`🔁️replica/🔒️lock/🩺️health/🦀️.rs:37-46`), so its `sinceMs` moves.
Not found: the log line of the 11:30:05 journal error itself.

## 2. Which step does not finish
Facts:
- Loop turns since 13:00 CET (12:00 UTC): 52 slow turns, median 278 s, max 654 s, 46 above 120 s. The `publish` lap is 110-500 s of each (some also `hot` 55-260 s).
- A turn that starts >= `resumeGapMilliseconds` = 120000 after the previous turn STARTED counts as a resume (`🏃️daemon/🦀️.rs:88,428-440`): `walk.uninterrupted=false` and `mark_resumed()`. So the daemon takes its own long turn for a sleep/wake. 67 "resumed (gap)" lines since 09:30 UTC.
- The walk gets one 50 ms slice per turn (`walk=50` in every slow-turn line) and has emitted no walk progress and no `scan` event today: it is still scanning. With 5 min turns it will not finish today.
- Even with short turns it would need a moment with no pending edit and nothing published by the walk. "Published N after 20231454 ms" (17:09 CET): the pending set has not been empty since 11:32.
- `.git/objects/pack/pack-f7b7...pack` (9.19 GB) is checked 128 MiB at a time and its progress fell back to the start at least 8 times today, so it stays pending.
Guess (not sampled here): the publish time is one-file-at-a-time NFS store writes and journal reads; g1-m18-656 sampled exactly that. 16 GB memory pressure and the build add to it.
Editing by agents is not what restarts the walk; the long turns are. Editing alone would still keep it from qualifying.

## 3. When are the held files published, and can they be overwritten
`unpublished-edits.jsonl` is a log of "waited too long", not today's whole work. The own journal holds hundreds of puts from today (e.g. 186 in the 15:00 UTC+1 hour); publishing works, slowly.
At 17:10: 223 distinct paths logged, none of them with its current content in own journal segments 126-131; 205 are ticket files, 18 source files. Of the 18, 10 have the same content in g1-m21's journal (their work, not lost): 5 `carried-source` files and packgate/head-schedule files. Not found in the journals of g1-m21, g1-m01 (last two segments) or g1-m14: 8 files:
- `.../🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🧪️tests/🧫️fixtures/history-containment.json`, `history-digest.json`
- `.../📡️spr/📜️history/🧪️tests/🔬️unit/➕️history-tail/🦀️.rs`
- `.../🌉️mcp/🏠️workspace/🧪️tests/🧫️fixtures/command-endings.json`
- `.../🏪️store/🧪️tests/🧪️supersede-replay/📇️history-head/🦀️.rs`
- `.../🪪️documentless/🧫️fixtures/⌛️chunked-read-ageing/🔣️.json`
- with a newer g1-m01 head: `.../🔄️sync/🖥️native/🎭️actor/🔗️actor-hub-link-and-bootstrap/🦀️.rs`, `.../🔌️actor-socket-types-bootstrap-control-and-folder-endpoint/🦀️.rs`
(Other origins' journals were not read.)

No ETA: they are retried in windows of 256 pending paths per turn (`🏃️daemon/🦀️.rs:501-510`); paths without a base also wait for the 64-per-round history check ("8 puts without a base wait").

Overwrite rules (completing the check changes none of them):
- Publish side, `publish_base_verdict` (`🎣️tiers/🦀️.rs:580-586`), head of another origin exists: edit on the applied head -> published; else clean line merge; else "hold"/"old-file" -> the local file IS REPLACED by the head (`🔄️engine-refresh/📮️publish/🦀️.rs` ~760-800), copy in `.cache/f/lost/`, ledger entry. This is the risk for the two g1-m01 files (and any file whose head moves before it is published).
- No head (the six other files): nothing to replace them with.
- Apply side (`🛬️engine-follow/🦀️.rs:341-345,450-475`): local bytes are replaced outright only when the fleet already has exactly those bytes; new bytes are merged, else kept.
- Seen live: 17:11:14 `carried-source/🧪️tests/🔣️.json` (local bc592c60) was replaced by g1-m21's 15:00 version 7da06777. bc592c60 is g1-m21's own 16:53 put, so it returns when follow gets there; follow is over 2 h behind. Copy: `.cache/f/lost/1798034445249-fc1b406c3a38/`.
- Because of the false resume, every file older than the current turn counts as "written before a resume": putting back an earlier fleet version (deliberate revert, generator output) is refused and the head restored (`🎣️tiers/🦀️.rs:454-458`). 684 stale-write rows on 50 paths since 11:30, mostly `📕️norm` schema files with g1-m04 heads. Bytes are in `lost/`.

## 4. Smallest safe remedy
As users (none of these is certain):
- No `repo replica` command completes the check; a restart/handover is not proposed (shared service, and the loop would be as slow).
- Do not rewrite or touch held files to "push" them: a new mtime changes the verdicts.
- Copy the 8 files above outside the worktree now if losing them would hurt.
- Pausing the permanent build and agent writes for 30+ min should shorten turns; only turns under 120 s stop the false resumes, and the walk also needs an empty pending set. Likelihood of completion today: low. Nothing needs it for publishing.
Code fix (not written):
1. Measure the resume gap from the END of the previous turn (`last_turn`), and detect real sleep during a turn with the independent heartbeat thread (wall-clock jump between its ticks). Test: language-agnostic fixture of turn (start,end,ticks) rows -> resumed yes/no: 300 s busy turn followed at once = no; 300 s idle gap = yes; sleep inside a turn = yes. Both twins; `🏃️daemon/🧪️tests/retirement.test.ts:26` pins the current line.
2. Bound the publish lap by time with the existing `publish_slice(round, Some(slice))`, keeping `round.left`. Test: a store with a slow-write fault, 256 paths -> every turn ends within the bound and all paths are published.
3. Give the walk `walkTurnMilliseconds` per turn instead of one 50 ms slice; move the pack check off the loop thread.

## 5. Fix (written in a scratch clone, NOT in live)
Patch: `replication-wake-and-slice.patch` (relative to `🔁️replica/🏃️daemon`, live text of 2026-12-22 20:37, unchanged today).
- Wake: `💤️wake` - a thread of its own beats every 1 s; only a silence between two beats counts, so a long turn is no wake and a sleep between or inside turns is. No platform code. The walk also verifies nothing while a silence is pending.
- Publish limit: the existing `publish_slice` and the so far unused pace `publishSliceMilliseconds` (2 s) for the watcher, hot and walk publishes; a round is kept until done (`🍰️lane`). Walk budget per turn: 10 % of the last turn, 200 ms to 5 s.
Tested: the TypeScript tests of the daemon (wake vectors against SQLite, retirement, pace, seal recheck): 7 pass, macOS.
NOT tested: nothing Rust is compiled or run (new laws in `🧪️tests/🦀️.rs`); Linux and Windows not tried.

## Correction to section 2 (from the session "End-to-end issue check and fix", its report `g1-m14-pack-check-and-slow-rounds-2026-12-23.md`, ticket 26/12/16)
The running daemon is native `fb1d489b` with sources of 21 December. Its long publish laps are `history_holds`, which reads the whole journal (20-22 s) for each path asked about (their 8 s sample). Present sources read it once per index, so a newer native alone shortens turns; the wake rule still needs this fix. Their change to objectsum/publish addresses the pack check restarting.

## For the user's decision
The running daemon only changes with a new native, and the `native` stage is held for the whole fleet (`✋️holds/🔣️holds.json`, reason "grant"). Neither their fix nor this one reaches the running service until that hold is released. Nothing was done to the hold.

## 6. Since 18:11 (from the coordinator; handled by "End-to-end issue check and fix")
g1-m14 published nothing from 18:11: the daemon hung 1200 s while publishing, its watchdog ended it, and it restarted receive-only ("not a sealed one of the store") although the seal matches; g1-m07, m13, m20 say the same. Fast rounds now do not mean the faults above are gone.

**Not covered by this fix:** a single store or journal call that never returns still holds the loop. The time limit cuts between files only, and judging a batch (`judge_round`) is not limited at all. Holding the loop free needs publishing on its own thread or a deadline on each store call; neither is written, and no law claims it.

## 7. The 168 unpublished files (20:25, by reading only)
- `held-back` is only a log line of `watch_unpublished` (`🔄️engine-refresh/👀️unpublished/🦀️.rs`): the path was in `report.retry`, or the whole publish was blocked (`scanned == 0`). Nothing reads the log to retry.
- 18:11-19:42 the daemon was unsealed (receive-only): `publish_ground` answered "unsealed", the pass returned empty, and the loop had already taken the paths out of its pending set. They were dropped, not held. 148 of the logged rows are from 18 h, 15 from 19 h. Restarts lose the pending set too.
- What brings them back: a new write to the file (watcher), or a tree walk that reaches it. No person has to confirm anything; `health.json` shows no finding.
- The walk has not got there: since the 19:42 start no walk progress is logged. It gets one 50 ms slice per turn (turns ~60 s), and publishes one chunk of 2000 of 512,918 paths per turn (~257 turns). Estimate (from earlier walk times): many hours.
- Relation to the fix: not the drop itself; the fix gives the walk up to 5 s per turn and shortens turns, so the walk would reach them in minutes (estimate). A small further fix would keep the paths of a blocked pass pending; not written.
- Of 164 logged: 118 head = own older version, 14 no head (both publish when reached). 32 have a head of another origin: on reaching them the normal rules apply (publish, merge, or the head replaces the file with a copy in `lost/`), so back those up first.

## 8. Why new files go out long after the files that mount them (22:50)
- The two samples (`🚪️io/🧭️route/🦀️.rs`, `🔤️text-overlay/📏️lines/🦀️.rs`) are in no origin's journal, with or without U+FE0F; the mounting files are (g1-m17, 21:46-22:13). So nothing to apply here: the publisher held or never published them. g1-m17 and g1-m10 have them on disk (`repo fleet mesh call <origin> listing`).
- Place (inference from code, not proven for these files): `📮️publish/🦀️.rs`, the put without base and without head. Only such a file asks git (`committed_paths`, 10 s for the round); with no answer it is `unchecked` "history" and goes to retry, while changed files go out without git. g1-m17's health also reports "puts without a base wait for a later round" (29 times). Its turns take 55-200 s on the 21 December native and no walk progress is logged.
- Neither the walk change nor the drop fix solves this: the paths stay pending but are held. A third fault. Not changed: the guard itself (it prevents resurrecting a deleted committed file).
- Written in `daemon-next` (not compiled): new files are published before changed ones in a round (needed, because the time slice can cut a round), and a changed `.rs` file waits while a file it mounts by `#[path]` is unchecked. Not covered: a target in another round's window that was never looked at, and TypeScript imports beyond what the module hold already does.
- At 22:41 `publishGround` was `unsealed` again for g1-m14, g1-m01, g1-m10.

## 9. `unsealed` on this Mac (22:51, by reading)
- Set at daemon start when no sealed snapshot of the store names the running binary (`🏃️daemon/🦀️.rs` `options.sealed_only && !sealed(...)`; `store_holds` reads every snapshot's seal, about 24 s).
- The store does hold it: snapshot `e13d499a7060` (21 December) names `fb1d489b`. So the look at start failed although the seal exists; a failed read over NFS is the likely reason (inferred).
- The running native has no recheck (no `daemon.sealed` or `sealRecheckMilliseconds` in the binary); current sources recheck every 60 s. It clears only with a restart that reads the seal. 19:44 was such a restart, not self-healing.
- Since 21:45:42 (restart after the 1200 s publish watchdog). Both earlier cases also followed a restart.
- While unsealed the old binary drops changed paths from its pending set. Do not release a batch now: check `publishGround` = `ok` first, and compare every released file with the own journal afterwards (a round takes 256 paths and may be cut by a hang).

**What a person has to do:** release the hold on the `native` stage and let the replica service on this Mac be restarted once (both are the user's decision). A restart alone ends `unsealed` if it reads the seal, so the 168 files can go out after `publishGround` is `ok`; only the new native rechecks by itself and keeps changed paths pending.

## 10. Is the macOS consent for network volumes the cause at 21:45? (23:05, by reading)
- The log does not show it: no EPERM or "not permitted" since 18:00, and the loop simply stopped after 21:23:47 until the watchdog ended it at 21:43:51. That fits any call that never returns.
- It is unlikely for this daemon: the same binary (21 December) read and wrote the store before and after, and writes its attest now. The macOS privacy log holds nothing for 21:40-21:47. Whether a dialog is open on screen was not looked at.
- The binary is signed (identifier `tech.semio.repo`, certificate "semio code signing semio-g1-server.fritz.box"); its requirement names identifier and certificate, not the file's hash. So a consent once given survives new natives that are signed the same way, at the same path: the permanent solution is already there for signed natives. Unsigned or ad-hoc binaries (test builds) are asked about each time.
- If a prompt is shown: a person answers "Allow" for "repo" (`~/Library/Application Support/semio/fleet/entry/native/repo`), or switches on Network Volumes for it in System Settings > Privacy & Security > Files and Folders.
- The `native` hold has the reason "grant" (an unsettled macOS grant), so releasing it and settling this consent belong together.

## 11. The mass replacement of 2026-12-24, 10:06-10:09 CET (read at 10:30-10:50)
### 1. Published? No old version of anyone's work went out
- 504 puts of g1-m14 since 10:00 (first 10:10). Each was written on the fleet head of that moment; none repeats an older journaled version. 71 are new paths.
- Where the previous head was another machine's (419), 381 were written after that head was made and 37 could not be compared (edited after the 09:46 backup). One was written before it: `🔌️plugin/🧪️tests/🪟️surface-fixture/📦️packages/🦀️rust/Cargo.toml` over g1-server's version; its diff only moves three dependency lines, nothing is lost.
- They are the newer work: 434 equal the 09:46 backup (replaced at 10:08, rewritten at 10:09, then published).
- Limit: a stale local file whose bytes were never journaled cannot be told from new work except by time.
### What is still old on this Mac
537 source files still hold the older head; their newer bytes are in `.cache/f/lost` and equal the backup. List: `replication-still-old.tsv` (535 own copy newer than the head; 2 to review, where g1-m15 wrote at 10:05: the bim editor manifest and the energy editor commands).
### 2. Mechanism
Facts: the loop hung 1200 s in `follow` and was ended at 09:34; the store was unreachable until 10:01; at 10:01:56 the script (TypeScript) daemon started (the native start had failed: `last-good` lacks modules) and reported `blocked: rebaseline` at 10:02:48; the native daemon took over at 10:03-10:04; at 10:06-10:09 it replaced files in long `follow` laps; no `stale-writes.jsonl` rows, so the publish rules did not do it.
Inferred: a rebaseline restore. It replaces every file that differs from the head and was not edited after its marker, published or not (`🔬️engine-compare` queues them, the apply takes the head, copy in `lost/`). Why the marker was set is not logged (register-lag guard is my guess). Not the unsealed backlog, not the held-back rows, not an hlc order error.
### 3. Again?
Yes. Nothing on this Mac changed that would stop it. At risk: any local file the journal does not have, after a long silence, a restart or a script-daemon take-over. Files already in this Mac's journal equal the head and are not at risk from this path. My daemon changes do not cover it.
### 4. For a person
1. Do not restart, `rejoin`, `rebase`, `undo`, `quarantine` or `confirm` anything; do not unpack the whole backup over the tree (it would revert newer work).
2. Check `publishGround` is `ok` and the log shows no `rebaseline`.
3. Restore only the files of `replication-still-old.tsv`, from the backup, each only if it still has the head's content; merge the two REVIEW files by hand.
4. Confirm every restored file appears in this Mac's journal; only then is it safe.
5. Until a fix is live: land work in small sets and check the journal; take a backup before any restart; after a store silence wait and compare before building on the tree.

## 12. What the 10:10 publication did to others (settles section 11)
The files "rewritten at 10:09" were written by the guard `keep-edits.py` (452 put back, 41 merges published), not by a person.
**Damage on other machines: 31 published files mount 40 files that no journal has.** The newer text of the mounting files went out; the new targets (ours, from 22 December, one from today) never did. Plugins fem, stdio pdf, norm, block, playbook, process, layout, imperative, energy and the trace clock do not build where this arrived: g1-m02, m07, m08, m11, m15, m16, m17, m18, m20, m21, m22, g1-server (g1-m01 in part). List: `replication-mounts-without-target.tsv`.
Correction: get the 40 targets published (write each again while `publishGround` is `ok`, then check the journal). They are new paths, so nothing of anyone is replaced. Decision: the coordinator or the user.
- The 17 "published after our edit" files (fem) are guard merges. Before: heads of g1-m04/g1-m05 (17-20 December) or none. Published: our backup text, same lines, now with CRLF line ends taken from the old head (15 of the 41 merges). Not old text; the verdict came from comparing bytes. The raster inverse was not published by us: live holds g1-m18's text and it is in the still-old list.
- Bim manifest and energy commands: all of g1-m15's 10:05 additions are in the result. The removed lines were moved (energy descriptions into `💬️descriptions/🦀️.rs`, which is one of the unpublished targets; the bim destructive mark into its loop). The merges are right.
- Seven files lack lines of another machine's last change from 17-22 December (1/1, 1/1, 6/6, 1/50, 7/9, 7/11, 4/197 lines: g1-m15 fem results view and viewer model, g1-m04 norm evaluators, g1-m08 sqlite snapshot, g1-server fem structure schema and a ticket compile-health.json, g1-m05 canvas gesture). Our text is newer; whether each removal was intended is for its author.

## 13. Follow-up (11:04-11:15)
### The 40 targets
At 11:13 CET none of the 40 was in this Mac's journal, so no machine has them through it. The daemon runs and `publishGround` is ok, but a publish turn takes 165-195 s, the pending set has not emptied since about 10:14 and four of the files are already logged as held-back again. No time can be given. The walk stood at 352,000 of 511,974 paths.
### One level deeper
Of the four files in `mounted-further.txt`, two are in no journal or commit; nothing else was found below them or above (crate manifests are there):
- `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/⚙️engine/🧊️3d/🧪️tests/🧫️fixtures/🌀️uniform-states/🔣️.json`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/⚖️checks/📇️catalogue/🧪️tests/critical-temperature.json`
Searched forms: `#[path]`, `include!`/`include_str!`/`include_bytes!` (also with CARGO_MANIFEST_DIR), Cargo `path =`. Not `mod` without a path, not files a test opens at run time.
### Line endings
Seven fem files were published with CRLF over a committed LF version (noise in their authors' diffs): gumball, patch-region, results-settle, snapshot-admission-and-registry, mode-wiring test, set-analysis-settings test, patch-material test. Twelve more published CRLF files already were CRLF in the fleet. List: `replication-crlf.tsv`.
### Lines of other machines that our publication dropped
| Author | When | Lines | Path | What is gone |
|---|---|---|---|---|
| g1-m04 | 20 13:07 Dec | 6 of 6 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📐️formulas/📇️catalogue/🧮️evaluators/🦀️.rs` | an import of CheckStatus/QuantityKind and evaluator struct fields |
| g1-m05 | 17 20:09 Dec | 4 of 197 | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🕹️interaction/🖱️canvas-gesture/🦀️.rs` | vertex edit gestures building Fem2dBoundaryVertexEdit, the CanvasBoundaryCommit intent, a load selection push |
| g1-m08 | 20 05:14 Dec | 1 of 50 | `✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs` | one import list |
| g1-m15 | 22 12:43 Dec | 1 of 1 | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📊️results/🦀️.rs` | the call naming the "Results view" surface |
| g1-m15 | 22 12:43 Dec | 1 of 1 | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/👁️viewer/🎭️modes/👁️view/🪟️windows/🧱️model/🦀️.rs` | the viewer caption call for the "Model view" |
| g1-server | 18 21:00 Dec | 7 of 11 | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️08/REPAIR-SEMIO-OS-FLOW-HOST-LAWS-TEST-BUILD/compile-health.json` | an older compile health record (revision, timestamp, one E0599 diagnostic) |
| g1-server | 19 14:50 Dec | 7 of 9 | `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🧬️schema/🏗️structure/🦀️.rs` | doc comments, a FemLoad id match arm, the analysis settings default |

## 20. Restored texts and the publishing rate (19:20-19:35, by reading only)
### 20.1 Will the 273 restored norm files be refused?
Very likely, on this Mac, by the publisher (receivers accept a put whose base is the current head; `shared-worktree/README.md:412`).
- Rule: `🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs:504-520` with `unproven_revert_is_stale` (`🎣️tiers/🦀️.rs:454-459`): content the path held earlier + file written before the last "resume" -> "the head stays": the file is replaced by the head, copy in `.cache/f/lost/`. Loop turns over 120 s count as a resume (69 of 149 turns since 14:00).
- A second rule exists in the present source, not in the running binary (no `burstFiles` string in it): 3 or more files written within 2 s that step back to older content are replaced (`📮️publish:485-502`, `🎣️tiers:373`), and a revert intent does not switch it off (read from line order).
- This morning's 10:06 replacement was the rebaseline, not this rule.
**The regular way (an author's command, not operator-only; it writes an intent into the shared store; NOT run):**
`repo replica intend --revert --path="✏️s/🔌️plugins/📕️norm" --max=2000 --minutes=240 --reason="restore the state before the rollback of 17 December" --language=en`
Effect: until it expires (at most 240 min) this Mac may publish the disk text of up to `--max` files at or below the path as the new head although it is older; the base is the current head (`📮️publish:478`, `🚪️engine-gate/🦀️.rs:61`). Every changed file below the path uses up one of `--max`, not only the 273, so set it above all norm changes (2000 is a guess). It skips the stale rules, not the rebaseline. The running binary carries the revert code (symbol names found; not exercised). At today's rate 240 min is not enough: the intent must be renewed, and each file checked in the journal. For the user to decide.
### 20.2 What limits the publishing rate
- Since 11:00 UTC 225 loop turns took 7.4 h; the publish lap is 85 % of it. Median turn since 14:00 CET: 115 s.
- **No new source file has been published since 11:00 CET.** Of 270 own events since then 4 are new files (ticket files, 12 h). The 9-38 an hour are changed files. So the about 540 new files will not go out as things stand.
- All 312 paths logged as held in the last hour are new files (no head). The publisher asks more of a new file than of a changed one (journal and committed history, `📮️publish`, `candidate`). `health.json` shows "puts without a base wait for a later round". `git log` for the 40 paths answers in 1.4 s from a shell, so git itself is not slow now. Which branch holds them in the 21 December binary could not be seen.
- Slowness (from the other session's sample of 23 Dec): that binary reads the whole journal for each path it asks about, 20-22 s each. Memory makes it worse: daemon footprint 2.7 GB (peak 4.1), swap 9.8 of 11 GB.
- Not a limit: claims (the loop does not read them), and `🗑️generated` (3.6 GB, 16,241 files): it is git-ignored, has no journal event, and removing it would not raise the rate.
- Ticket files do compete: 101 of 119 publications since 14:00 (report-live-tree.md 41 times, kept-files.txt 33, fleet-row.py 14) and 266 of the 312 held paths. Fewer rewrites help a little; they do not unblock new source files.
- The last time new files went out in numbers was the first round after the 10:04 restart (71 at 10:10). A restart also caused the replacement that morning: not without a backup, and the user's decision.
### 20.3 The 42 rewritten files
At 19:21 none of the 42 is in any journal. All exist here; each was logged as held-back up to 8 times (11 h, 12 h, 18 h). The 12 machines still have the mounts without the targets.
