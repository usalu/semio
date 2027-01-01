# 🧱️ The second build of the new sync program: what has to be in it before a second Mac gets it

## 0. BEFORE ALL OTHER POINTS: own unsent lines never vanish unseen (coordinating session, 1 January, about 03:05)
**Why:** worker-readiness sorted the set-aside texts of g1-m20, m21, m22 since 27 December: 372 texts with 5,747 own lines that stand nowhere today; 332 by ordinary changes of other authors, only up to 40 by the hub's landings (`own-texts-possibly-lost-2027-01-01.md`).
1. Joining as today where it works. Where it does not (one new file by two authors; lines that exclude each other): **the own text stays in place, the arriving one is laid beside it, the author gets ONE clear entry.** All other files go on.
2. **The same at a new start.** g1-m22: 65 texts replaced within four minutes of the start on 29 December, 02:29:31. Test: "a new start keeps every own text".
   **The real case, whole** (worker-readiness, 1 January; `g1-m22-new-start-2026-12-29.tsv` in its ticket folder, logs `~/.local/share/semio/m22-start-logs-2026-12-29/`, texts `~/.local/share/semio/set-aside-secured/g1-m22/`): 02:29:28 "exit 137", killed hard; new start 02:29:31; from 02:30:21 to 02:37:15 90 texts set aside, 89 in no journal. The winning events were mostly OLDER (67 of 28 December, 16 of the 27th, 5 of the 26th, 2 of the 29th). 65 files lost own lines that stand nowhere, 15 more one or two lines.
   **Test from it:** own unsent edits on several files, older and newer events waiting for the same files, SIGKILL, new start. Expected: every own line is still in the file, or the file waits; nothing replaced whole. Also with a saved state OLDER than the last edits (a hard end comes before the next save).
   **CORRECTED, 1 January, 03:30: it was a RESET, not a plain new start.** Our healer on g1-m08 called `rebaseline` at 02:29:08; the kill at 02:29:28 was part of it. Second case: g1-m15, 29 December, 22:30:15, called by g1-m03, 101 texts. Ordinary `restart-replica` orders since 27 December: 0, 1 and 4 such texts.
   **Cause in the code:** `editedAfterRebaselineV1` (`🛬️materialise/🟦️.ts`, twin `rebaseline_edit_verdict` in `🎣️tiers/🦀️.rs`): a file older than the marker counts as the stale tree once the fleet's head has moved past the applied row. Unsent work is not asked for.
   **So two tests:** a reset with unsent work keeps every own line or lets the file wait; a hard end with an older saved state (not yet shown to do harm).
   **Until then:** `healer-no-rebaseline-stage` (29 December, 02:38, 1 file, fits live) switches `rebaseline` and `restart-wedged` off; decision asked of the coordinating session. Not covered: orders to the boot stage (`supervisor-restart.json`: m12 `adopt-store` of 27 December, m19 `rebaseline` of 22 December, m04/m05/m13 of this night). To read: are they carried out, what does `adopt-store` do with own work?
   **WHERE THE JOINING GIVES UP, first place found (1 January, 05:10):** `🛬️engine-follow/🦀️.rs:313`: an own text counts as already published if the lineage knows it OR a copy of its sum lies in the store. Then the arriving version is taken whole. Shown with the installed program in `base-trial.py`, case 6 (a, b, e against c); the mended program joins.
   **Who writes copies:** only the sync: `📮️publish` before the journal entry (a failed step leaves the copy behind: the forgotten files), `🏛️reassert`, and `📣️conflicts` `store_losing` (every set-aside text). So a copy of a set-aside text is a CONSEQUENCE and proves no cause (201 of the 372 have one). A text put back by hand after being set aside is exposed again.
   **Tests to add:** copy left behind by a failed publish, then an arriving version: joined. Text set aside, put back by hand, then an arriving version: joined.
   **An open reset: g1-m08 (read 1 January, 06:08; installed text).** `rebaseline` of 28 December, about 00:33, still open; sync off since 1 January, 05:51:32. The rule for a reset ordered by a healer or a person (`by` neither `lift` nor `join`): kept is only what was written at or after the marker (`edited_after_marker`, the applied row is ignored) and is no known earlier text; everything older that differs goes to `lost/`, and a file without a head is removed.
   - Removing the marker is no way: the Mac then sends its differing files at once, and `register-lag` can set a NEW marker with today's time, which sets nearly everything back.
   - It ends only if at one moment: queue empty, every origin read to its head, comparison of all rows done, heads queued once more and empty again.
   - The new text (`published` in `rebaseline_edit_verdict`) keeps never-sent texts that are newer than the head or have none; an own text OLDER than the head is still set back, and `holds_published_bytes` counts a copy in the store as sent. **Point 0 has to close both.**
   - Tests: an open reset taken over by the new program with own texts older and newer than the head, with and without a copy; `register-lag` on a Mac with unsent work sets nothing back.
3. Tests from ten real pairs of the 372: own, base, arriving text, and what must stand there afterwards.
4. No file stays apart for ever: how the author ends it with one command (mine, theirs, joined by hand), and when it is asked again.
5. **No second Mac gets the new program without this.** g1-m14 gets the first build as tested; changing its text would void its proofs.
**Order:** by day, after the proofs of the switch. First a page with the design, read by the coordinating session, then code.
**The page begins with:** where the joining gives up today, read in the text of the installed program, with three of the 372 as examples.
**What the author's AGENT sees** (coordinating session, 1 January, about 03:30): most writing is done by agents, and an entry nobody reads does not help. The message has to reach the session that wrote the file, at its next step. To find out: how a file is tied to the session that wrote it, and what shows a message at the next step (a hook, the answer of the next `repo` command, a marker beside the file); what happens when that session has ended.
**One command, mine / theirs / joined, always securing the given-up text:** agreed by the coordinating session.
**The 372:** into live-is-whole's list only as far as they unlock something; the rest by worker-readiness' page for each Mac, so nobody is asked twice.
**Rule in force for all since 1 January, 03:28** (`coordination-2026-12-31.md`): no new start of the sync on a Mac with own unsent work.
**To settle on that page:** what the other Macs see while a file is apart (the own text is not sent over theirs unseen); deletions arriving over own changes; a set in which one file is apart; files nobody edits by hand (locks, generated); what "own" means after a restart (by the last sum applied, not by the time); what happens to the 372.


Written 31 December 2026, 22:35. The FIRST build (source 035877a8…) goes to g1-m14 alone, exactly as tested. Nothing on this page is in it.

## Order, by the word of the coordinating session
g1-m14 (first build), then this build, then g1-m21, m18, m15 (its memory first), m16; receive-only Macs last.

## 1. Waiting files are not forgotten when a publishing step fails
- **Proven on g1-m18:** 18:53:48 "NotFound, No such file or directory" (log saved by worker-readiness), after it seven new files were never offered again. `forgotten-by-the-sync-2026-12-31.md`.
- **Cause (read):** the paths are taken out of the waiting set before publishing and not put back on an error. The present program loses all of them, the new one up to 256.
- **Cure written, not run:** `sync-keeps-waiting-files-2-stage`, 4adbfce3…, 7 files. It also lets one bad file fail without holding up the others.
- **First the tests without the cure** (`…-2-TESTS-ONLY-stage`, 33844e06…, never to land), and a red counts only at the assertion named beforehand. Then with it, then the whole suite and the short tests.
- Open: 250 ms instead of 1 s for the first pause (the daemon's schema has that pair); putting the authority requests back is not tested.

## 2. A set that stays open has a limit
- Two kinds of sets (read in both programs, 31 December, 22:20):
  - **A**, the mark `set {id, size}` in the journals: 300 s for a missing member, 900 s in all, the same in both programs. Nothing to do.
  - **B**, the file `open-set.json` beside the sender's journal: only the new program writes and reads it, and a receiver holds its files without any limit. None existed in the store at 22:19.
- **How B can stay open (read by a worker, not checked by me):** a file is announced and then held back by the sender (first-start list, a name collision, a damaged object).
- **Wanted by the coordinating session:** do not weaken B more than needed, because it can hold new files and the changed files that need them together. **A limit, a loud reason, then file by file with the NEW files first.**
- A set that loses a member on the sender's side completes without it. A test for each.

## 3. New files and the files that name them leave together
- The lesson of 31 December: at least five base crates were broken on live because a changed file came and the new file it names did not (pack-json, row-thumbnail, history deflate and others). `one-machine-only.md`, `forgotten-by-the-sync-2026-12-31.md`.
- Order of arrival is no protection: in the trial of 20:08 step 2 was in place on g1-m21 20 min 41 s before the newest text of step 1.

## 4. A change the file watch has missed
- Found only by the full walk. No upper limit in either program. By the published figures of 21:58 the worst case is about 55 minutes on g1-m16 and 8 on g1-m14 (calculated); on g1-m15, m18 and m21 possibly hours.
- Seen: three files of g1-m16, written 21:31:04, came at 22:05:06.
- Test named, not written: `tier_tests::a_change_the_watch_misses_is_published_within_the_declared_bound`; the daemon first needs a clock that a test can set.

## 5. A publication over somebody else's newer text without naming a base
- Seen at 21:58:41: g1-m18 replaced g1-m16's two backbone files; `queues_empty()` was gone and the plugin runtime could not compile. Blocker g1-server-4174.
- Open question: does the program let that through on purpose, or is it a gap? To be read in both programs.

## 6. Before the switch on a sending Mac
- Files the OLD program has forgotten are held by the new one at its first start until somebody changes them. **They come to live beforehand, by the rules of the relief, from a list per Mac.** Not by rows below `.cache`: that folder stays closed. The program must not send them by guess.
- After the first start the program writes the exact list to `origins/<mac>/first-start.json`.

## 7. A Mac that has only received must not send by itself after a restart
- Seen 31 December, 22:38:56: g1-m11's sync restarted (22:37:08, a signal from that Mac), found its seal and sent 14 old files within 108 s; a guard of worker-readiness switched it off at 22:39:01, 29 s before its status turned "ok" with about 2,100 more files waiting. Put back at 22:57:07.
- **Rule of the coordinating session:** nothing older than the restart leaves without a list that somebody has seen. **Test: "restart by interrupt, seal found, no list".** Before any Mac of that kind gets the program.

## 8. What arrives over an own, unsent text
- **A changed file is joined** (seen on g1-m08, g1-m02, g1-m22): live's lines come in, the own ones stay; taken back later, the own ones still stay (g1-m08, `🧬️dispatch`, 22:40 to 22:57).
- **A NEW file that two people have written is replaced** (g1-m20 `🧳️receiver`, 23:01; g1-m17 `🎯️action-handoff`, 22:04, after which its tools no longer loaded).
- **Tests:** "joined on arrival, then taken back"; "two authors, one new file": the own text is kept and shown, not replaced.
- **Rule for our relief from now on:** a new file never lands where another Mac holds an own one, unless its author has the entry BEFORE.

## 9. Fewer questions to the hub's store when nothing is new (worker-readiness, 31 December, 23:40)
- **Now (read by worker-readiness, live and installed alike):** every 250 ms `📒️journal/🔭️rounds/🦀️.rs` `read_all` asks `head.json` of each of the 23 Macs. The store is mounted without keeping folder attributes, so each access asks again for every folder above. **Calculated: about 370 questions a second per Mac, for "nothing new".**
- **Change:** ask `read_flat_heads` once per round (one look at the folder `v1/heads`, listed only when it changed), read only origins whose head lies behind the cursor, and hand that head in as `known`. About 3 questions per quiet round instead of 92.
- **Safety:** the flat head is only a hint and may be missing or behind. So a full round as today about every 10 s; an origin missing in `v1/heads` is read as today.
- **Tests:** nothing new means no access below `origins`; one origin ahead means only that one is read; a flat head that is missing or behind is found by the full round.
- **Before (measured by worker-readiness, 31 December, 23:30:17 to 23:31:18, three spans of 20 s, questions a second, the whole Mac):** g1-m14, quiet: 1,578, 1,553, 1,686. g1-m21, slow: 1,491, 2,117, 2,002. All Macs together: 31,337, 29,921, 32,705.
- **Expected:** g1-m14 about the same after the FIRST build (it asks as often as today); lower by up to 370 only after the second.
- **Count anew right before and after each build:** `python3 store-requests.py 20 3` (ticket folder of worker-readiness, one minute, on the hub only), because other roles on the Macs change meanwhile. Table: `who-asks-the-store-2026-12-31.md`.
- **Before writing it:** To read before writing: does anything else in the round depend on `head.json` being read each time (liveness, retired origins, segment change)?

**The weight of it (worker-readiness, 31 December, 23:50):** about two thirds of all questions to the store come from the sync. Measured: a calm Mac about 1,600 a second, g1-m11 with the same roles and its sync off about 530 (one comparison, one Mac).

**FIXED PART of the second build, by the coordinating session (1 January, 00:10), and where it is stricter than the above it counts:**
1. `read_flat_heads` in the loop; single heads only for origins whose entry has changed, and **a full reading once a minute** as a check (instead of every 10 s).
2. 250 ms only while something arrives; with nothing new the pause grows step by step to 2 s and falls back at the first new entry. A person must not feel it: at most 2 s until the first file.
3. An origin whose program does not write `v1/heads` is asked singly.
   **Looked up on the hub, 1 January, 00:27:53:** all 22 origins that have a `head.json` stand in `v1/heads` with the same segment and bytes, written 0.0 to 1.5 s after it, whatever program they run. Only g1-m09 has neither. So no origin has to be asked singly today; the rule stays as a safeguard.
   **Two traps:** the state is in the file NAME (`origin_segment_bytes_…`), and an origin can have two entries (g1-m04: an old one of 236 s before was left behind), so the highest counts. The folder also holds 9 `._` side files of macOS; skip them.
4. **A test that counts the questions of a quiet minute: under 200 instead of 22,000.**
Count g1-m14 with the first build as well, for comparison.

**9b. A second, smaller place:** `🏃️daemon/🛡️fleet/🦀️.rs` `watch_store` reads the attestation, retirement and refusals of ALL origins whole, every 5 s (`VIEW_MILLISECONDS`); calculated about 80 questions a second. Either look at each file's time first and read only what changed, or a longer pause. **Look up first who needs these within 5 s** (the judgement of the fleet and the canary use them); if nobody does, the longer pause is the simpler way.

**Limit of all these figures:** calculated 550 to 660 a second, measured 1,600; the difference is not explained (perhaps how NFS 4 is counted). So they give the order, not the amount; the count before and after decides. Ranking: `who-asks-the-store-2026-12-31.md`.

## 10. In the same program, not the sync: a lent job can get more memory (remote-exec, 31 December, 23:55)
The sync and the native `repo` are one file, so this comes with the same build.
- **Fault (reproduced by remote-exec on the hub with the installed `repo` of 22 December):** inside a lent job a compile unit that needs more memory than the grant can never get it, on any Mac, however much is free. It ended `play`'s first component at its last step.
- **Cause:** the native growth client always hands on the job's grant as parent; that row, written by the TypeScript agent, has no `revision` and carries a `rebuildScope`, so the native side refuses it.
- **Fix, written by remote-exec, no stage yet:** `…/📚️library/🏃️process/🦀️cargo/🛤️native/🌱️growth/🛤️port/🦀️.rs`, `Native::from_environment` leaves out a parent that cannot be borrowed or has no `revision`, as the TypeScript twin does (`independentEnvironment`). One corpus for both: `borrowable-parent.json`, with a new case.
- **Evidence:** `why-a-lent-job-cannot-grow-2026-12-31.md` in the ticket folder of remote-exec.

## Conditions for g1-m14 (first build), for reference
All 284 tests (273 passed, 11 ignored, none red), the program file from the release build with both sums, the trial of old and new program side by side there AND back with the same comparison of files, waiting files and held files, the replay of 24 hours of real journals through both programs with one round made artificially long, memory of both, the fresh list of its unsent files, the word of the coordinating session.

## 11. Memory: a fixed part of the second build, before g1-m21 (coordinating session, 1 January, 01:00)
Published at 00:58, MB of `role replica`: m21 4,994; m08 4,534; m07 4,106; m10 4,080; m18 3,806; m02 3,756; the others 1,900 to 3,100. My page `replica-memory.md` expected 2 to 3 GB. On g1-m21 twelve requests wait up to 253 minutes, while the processor is 85 % idle.
- **First the cause, by reading:** does the allocator keep the peak of a save? Then giving memory back after a save is the smallest cure. Read so far: the program names no allocator of its own, so it uses the one of macOS. On 28 December the records of 16 Macs showed jumps of 1 to 1.5 GB that went back after one to two minutes, which speaks against it.
- **Measured 1 January, 00:59 to 01:06, footprint published by six Macs, read every 5 s (first 24 changes of each; m21 and m14 once more at the end):**
  - g1-m14: 2,625 to 3,377 MB and back, three rises in about three minutes. g1-m10: 3,027 to 4,163, up and down.
  - g1-m07: about 4,570 for two minutes, then 2,977, 4,222, 3,054.
  - g1-m21: 4,886 to 5,017 for over three minutes, then 4,446, and 3,294 at 01:06.
  - g1-m08 stayed at 4,481 to 4,608, g1-m18 at 4,016 to 4,631, for about four minutes each: not seen to fall.
  - **So on m07, m10, m14 and m21 the allocator gives the memory back.** Giving it back after a save is no cure there; for m08 and m18 it is open.
  - Two questions instead: what is held for MINUTES on m21, m08 and m18 (a save should be shorter)? And why does the lowest value differ, 2.6 GB on m14 and about 3.0 on m07 and m10?
  - How to look: the sync's own log of saves, folds and tree walks beside these values, on one Mac, by time.
- **(a) Saving straight from the tables:** 1.0 to 1.3 GB off the peak, 150 to 250 lines. **A first step exists: `save-lean-stage` (28 December, 5 files; all bases still fit live on 1 January, 00:59).** The written file should stay the same byte for byte. Never compiled, never measured.
- **(b) Dropping old deletions of git objects:** 0.37 GB for good, under 100 lines. Needs an answer for a Mac that comes back after a long silence (rule in `replica-memory.md`).
- **(c) One register instead of two:** only an estimate for now.
- Order: first example for the switch, proofs of g1-m14, then this. If the user starts the session `sync-memory`, it takes (a) to (c) over: give it `replica-memory.md`, `save-lean-stage`, `memory-trial.py`, `memory-pair-trial.py` and this section.
- g1-m14's program stays as tested.

## 12. A file deleted in the fleet that still lies on one Mac as "new" (worker-readiness, 1 January)
- **Case:** g1-m21, `🛰️sidecar/🚦️ready/🧪️tests/🖼️image-guard/🟦️.ts`, sum there 37139aa8…, written 17 December 12:09:26, deleted by g1-server 18 December 21:24:10. `~/.local/share/semio/m21-deleted-elsewhere-2027-01-01.tsv`.
- **Read on 1 January, 01:20:** in the 271 segments of all origins changed since 16 December, this path has only that one deletion and no later put. Not on live. So it was not sent again in 14 days. **No proof:** why it waits is not known, and a cure for the forgotten files (point 1) could send exactly such files for the first time.
- **Rule to hold:** the deletion in the journal wins as long as the file is unchanged since; changed after the deletion, it is the author's work and is held for a person, not sent by itself.
- **Tests, before the cure for the forgotten files is built:** (a) present, unchanged, deleted by another origin, then restart and full walk: not sent, not lost without a copy. (b) the same, changed after the deletion: held and reported. (c) the same path written anew after the deletion, on purpose: how does it leave?
- The time of the file alone is no proof of "unchanged"; compare the sum with the last one applied or sent.

## Lists of unsent files keep rows of files that are gone
`waiting-files.py` and `mNN-unsent.sqlite` only add. g1-m21, list of 01:00: 28 of 490 "new" files no longer exist. Good enough for securing texts. **Before every count, landing or program change: ask with the verb `listing` first** (490 files in under a minute). Concerns also the lists of 23:02 to 23:15 for m17, m20, m02, m22, m06, m08.

## 13. SOLVED (1 January, 06:35): the hub's repeats are orders of the healer's manifest sweep, not a fault of the sync
`🚑️healer/🧹️disk-sweep`, coordinator only, every 5 min: a Mac holding an OLDER KNOWN version of a manifest gets live's text sent again (`reassert-authority`). Macs that no longer receive never take it: about 2,000 a day (31 December: m05 1,985, m03 459, m12 109). Since 23 December only for texts a journal knows (`unproven` otherwise); 20 to 22 December 804 for unknown texts. Cure: in the healer stage, only for Macs that receive.
**For the second program one hole closed with it:** in a change set a member whose named base equals the local text counted as "may be replaced", though that text may be unsent work (such orders named it as base until 22 December). Now the base counts only if a journal knows it.

### Before it was solved: the hub sends received texts again as its own (live-is-whole, fast-landings; measured 1 January, 05:21)
- `received-sent-again.py "2026-12-31 00:00"`: g1-server 2,206 times, last 05:19:34; every other Mac 0. Same text, OLD base, often inside sets (5, 50, 44). Two went over a newer text: 31 December 19:13:18 over g1-m16's 36bd6c61 (0.7 s), and g1-m21 at 19:24:29 over g1-m18's raster manifest (491 s, looks different).
- The file on the hub was last written 18:19:12, one second after g1-m16's sending: not edited. So the hub's record does not move on when such a file arrives (it still names the base from before 18:10).
- **Counted back to 24 December (05:26):** hub 16,754 times, about 1,900 to 2,200 a day, in bursts (31 December: 327 from 6 to 7, 201 from 22 to 23); eight other Macs 109 times together, last on 30 December. So NOT the hub's other program (8c3af72f, running since 31 December, 06:34), which was fast-landings' lead. Over a newer text without naming it as base: hub 31, m21 6, m07 1, m15 1 (big landings may be among the 31).
- **Next step:** lay the bursts beside the landings, settle, arrival and the making of stage copies.
- **To find out, before the switch:** why only the hub (settle, arrival and landings run only there); does the record stay unverified after an own landing of the same path; what triggers the new sending (walk, hint, landing).
- **Law:** a received text is never sent as an own edit, and never over a newer one. Test from this case.
- A kept file (own text stayed, arriving one set aside) leaves without a base and goes over the others' text: shown 1 January, 05:19, g1-m12 `👁️progress`, 0 of 14 landed lines left at the receiver. Belongs to point 0.

## 14. The drift check replaced unsent lines (found by the review, 1 January, 06:40; closed in check-7)
`🔄️engine-refresh/🔭️drift`: a file that differs from the fleet's head, is not waiting to be sent and is older than 15 minutes was replaced (old text to `lost/`). It never asked whether any journal has the text. So it replaced: files of the first-start list, kept edits after a restart (kept in memory only), and unsent texts whose hash was in the ring. Now bytes no journal carries stay and count as pending.
**Price:** a torn file looks like unsent work and is not healed by this check any more.
**Still open (older ways, from `second-build-review.md`, for the third build or after the first compile):** lines typed between the order to restore and the next turn; the publish verdicts `hold`, `deleted`, `clash-head-stays`, `stale_writer_holds`, `stale_by_stamp`; an unsent file where a peer makes a folder of that name. Each keeps a copy in `lost/`.

**Correction to point 13 (1 January, 07:05, found by worker-readiness):** the sweep DOES take own lines, on Macs it does not ask about. A repeat goes to every Mac with a new time. On a Mac that only receives (and on a sending one with a copy of the own text in its store) it replaces an own unsent text. Case: asked 07:02:07 for g1-m05 and g1-m12, sent 07:02:16, two own manifests of g1-m17 replaced 07:02:20. Test in check-8: `a_repeat_of_the_version_a_machine_already_had_never_replaces_its_unsent_text`.

## What one left-behind file costs (read 1 January, 11:25)
Today's program (source at f7277870b18, `📮️publish/🦀️.rs` and `📜️engine-history/🦀️.rs:80`, `:48`): a new file waiting for git is stored first (`store_blob`), then `published_by_others` is true after a restart, then `stored_shas` reads every segment of every origin (387 MB on 1 January), on some ways `path_journal` again; then one question to git for the whole pass, 10 s; no answer: back into the list. Once per pass, up to three passes a round, every round. The number of files hardly matters. Second program: kept journal index, git beside the loop with 2 s, content stored only when sent. Measured on neither yet; trial after the memory trial.
Measured on the hub at 11:24 (load 31, 809 commits): today's question to git, `git log --name-only` over the whole history, 36.7 and 25.7 s for 310 MB of names, with a limit of 10 s; the second program's, the same with `-- <paths>`, 0.14 and 0.10 s for 100 files that never were, 0.05 s for one.
- Journal index of the new program over the real journals, calculated 11:35: 1,157,053 events, 798,308 contents, about 31 MB (limit 200 MB, above it the index would be dropped and everything read anew each pass).
CAREFUL (11:45, fast-landings' measurement): m07 reads about 830 MB within 40 s in one go, twice the journals, which fits `stored_shas` + `path_journal`; but 40 s do not fill a "publish" of 215 s, and m16 with fast rounds reads as much in eight minutes as m07. So the double reading is likely and explains a part only. Forecast before m07 is cleared: "publish" falls by 40 to 60 s at least and the bursts stop.
AGAINST my forecast, before the clearing (fast-landings): m07's "publish" fell from 215 s (11:39) to 23 s (12:05) without being cleared, 24 files still missing on live. So "one left-behind file is enough for a slow round" is not right as a general sentence; by the source it needs a waiting file whose content already lies in the store and was not put there since the last restart, and a pass that looks at it. A fall after the clearing proves the cause only if the bursts of 800 MB stop for good as well.
