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
