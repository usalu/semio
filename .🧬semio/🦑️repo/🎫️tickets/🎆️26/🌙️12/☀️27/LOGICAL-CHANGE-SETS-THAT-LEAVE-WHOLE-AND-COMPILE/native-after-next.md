# Native work for the program after the next: the sealed code

## FIRST OF ALL: a restart must not let paused deletions out, and a worker must not lose an old pack too early (30 December, worker-readiness)
Case: the hub's sync was ended twice (20:19, 20:23) and started anew. 96 deletions went out that waited for a person, 60 of them the files of 15 git packs, 6 of norm. Page: `☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/old-packs-removed-by-a-restart-2026-12-30.md`.
1. **The pause survives a restart.** The installed program keeps it in memory only. Live's source keeps it in `.cache/f/delete-breaker-publish.json` (`🚪️engine-gate/🦀️.rs`, `keep_publish`, `restore_publish`), so it belongs into the NEXT release, not the one after. Still to show by a test: a restart between the pause and the next round, and a missing or damaged file. A trial agent works on it.
2. **An old pack goes only when a pack that covers it is there.** `replacement_held` (`🛬️engine-follow/🦀️.rs`) is content with any other complete pack. g1-m02 and g1-m20 dropped the 8.56 GiB pack about ten minutes before they had the new one. Red test and cure in work, held.
3. Until both are installed: no restart of the hub's sync on purpose.

## Old waiting files get a guaranteed share of every round (30 December, worker-readiness)
What waits to be written is taken newest first (`apply_key`, `🛬️engine-follow/🦀️.rs`). On machines with long rounds new files keep coming, so the old ones never have their turn: at 21:12 m18 still lacked 43, m15 42, m10 30 and m21 19 of 66 files that the hub had sent from 19:30 to 20:00; m16 had all of them within 1.3 minutes. A landing is there only in part, in no fixed order, and code meets half of a change.
Wanted: a fixed part of every round (for example a third) goes to the oldest waiting files, or the order of publication for source. Test: a queue into which more new files come per round than it writes; every file is written within a bounded number of rounds. Belongs together with the "receiver order" in `next-binary-progress.md`. Page: `☀️27/EVERY-WORKER-READY-AND-SELF-HEALING/arrival-delay-2026-12-30-evening.md`.


## FIRST: take nothing without the holds
The updater (`🏃️daemon/🔄️update/🦀️.rs`, called by `Ports::check` in `🛡️fleet/🦀️.rs`) takes a sealed binary whose digest equals the sources in the folder, without approval and without asking `native` or `self-reinstall`. Way 1 (`🛟️supervise`) asks them already. Rule: both ways ask the same function; unreadable holds count as held; a withdrawn binary is refused in its sealed copy too. Tests: held, released for this machine, released for another, file missing, withdrawn. Reasons: `one-machine-only.md`. If case 3 of the trial (the new program goes back to an older sealed one) is red, this rule moves into the present version.

## Read the policy schema once, not on every call

29 December, sampled in a debug build: `echo_revert_window_seconds()` parses the whole 202 KB tiers schema for every published file, about 85 % of a send. 17 functions of `🎣️tiers/🦀️.rs` parse it on every call (21 places in the file parse it; the rest keep the value): `event_daemon_policy`, `echo_revert_window_seconds`, `stale_base_slack_seconds`, `stale_base_floor_milliseconds`, `blind_put_policy`, `kept_clash_older_policy`, `kept_reapply_mode`, `ring_const`, `stale_writer_grace_seconds`, `baseless_put_policy`, `stale_writer_comparable_bytes`, `rejudge_policy`, `drift_audit_policy`, `publish_policy`, `retirement_policy`, `held_reassert_per_turn`, `catch_up_stage`. To do: keep each value (read once), with a test that counts the reads.

## Memory of paths and digests (aim: the whole process under 2 GB)

29 December, estimated by reading (201,000 paths, about 620,000 events at 506 bytes a line, 609,000 contents, average path 158 bytes): kept journal index about 200 MB (rows 105 to 130, path keys 48, content set 17), manifest 80, register 90, lineage 85, bases 55, rings about 60. The same path text is a key in six of them (about 215 MB) and every digest is a 64-character `String` (about 100 bytes instead of 32). To do: one path table with numbers as keys, digests as `[u8; 32]`, stamps as numbers. These structures explain well under 1 GB of the 3.5 to 4.3 GB measured today; measure before building (walk list, state snapshot copy, allocator retention).

## First: walk the committed history once per commit, with progress

29 December. The candidate only moves today's question (`git log --name-only -- <names>`) into a thread without a time limit; it repeats per new commit and shows no progress. To build: one `git log --raw` walk per tip off the loop (paths and blob ids from the same tree comparisons), read as a stream (on the hub over 86 MB), kept on disk by tip (only `old..new` is walked for a new one, a half-written result is none), with "n % done" on the held files. Estimate: 200 to 220 lines of program, about 100 of tests, about 2 hours and one compile.

29 December 2026. Only noted; nothing of it is built. The script side of the first point is the stage `code-cleanup-renames-first-stage`.

1. **Rename before delete** in `prune_store` (`🔁️replica/🛟️supervisor/🔏️code/🦀️.rs:161`) and in `prune_keeping` (`:119`): rename to a `.tmp-prune-` name, set its time to now, then delete. A rename that finds the folder gone was won by another machine. Count what could not be removed and tell it once per pass (`share_code`, `🏃️daemon/🛟️supervise/🦀️.rs:142` and `:273`, drops it today). The words and the prefix are `CodePrunePolicy` of the resilience schema; the vectors are `🛡️resilience/🧪️tests/🧫️fixtures/🧹️code-prune.json`.
2. **Notes of use:** the native prunes must keep a local copy that a living process runs from (`CodeUse`, `.cache/f/k/use/`, from `relay-room-and-sealed-code-stage`).
3. **A bound on `publish`** (`🔏️code/🦀️.rs:144`). Asked for together with the two above; not studied here.

The store's leftovers are made where the pruning runs. The hub runs the native program, and by its attestations so do most workers, so the script stage alone is unlikely to stop new folders without a seal.

## `core.fsmonitor`: the sync stops writing it (from lean-builds, 29 December)
Today `normaliseGitConfigV1` (`🌿️git/🟦️.ts`, list `wanted`) and its twin `🌿️git/🩹️heal/🦀️.rs:77` set `core.fsmonitor=true` on macOS and Windows and overwrite any other value. On the hub macOS loses file events, git waits for marker files that never come: `git status` took 16 s without the monitor, 46 s and over 200 s with it. Where nothing is lost the monitor helped (27 s to 7 s).
Rule: the sync does not write this key any more, neither true nor false. A value that stands there stays, whoever set it. The `true` that we wrote on every machine is taken out once by hand during the rollout, after the user's decision, not by code. The sync's own git calls keep switching it off for themselves.
Tests: no key, true, false, each unchanged after a heal.

## The walk takes recently touched folders first
A lost event is found only by the walk of the whole tree. On the hub that is up to about 25 minutes, on a machine with long turns almost two days (m18: 2,000 of 533,000 paths a turn).

## Noted from the tests of 29 December, not for this version
- An order for a reset that is taken away while the program runs: the finding `rebaseline-at-risk` is never resolved without a confirmation, publishing stays blocked until a restart. It should be resolved when the marker is gone.
- A half-done reset (m08: register partly rebuilt) has no test. By reading, follow fills the missing files and the old work is kept.
- The number of kept old files is not in the attestation; it can be read only on the machine.
- Three child processes without a limit of their own: the guard's `git ls-files`, the tool-check runner, `git merge-file` in the landing.
- The test helper `git(...)` in the daemon's `📮️.rs` runs with git's file monitor on.

## The author is told when a version is set aside
Today and in the present candidate a refused edit goes to `.cache/f/lost`, into the conflict ledger and as a `stale-base-write` finding into `stale-writes.jsonl`, which the blocker reporter folds. Nobody writes to the author. Wanted: one message per file through the agent mesh of the machine where the edit was made, with the file, whose version is live now, the path of the copy, and how to merge; at most one per file and hour; both languages. It can be done outside the native program, by the sidecar that reads `stale-writes.jsonl` already (`📣️stale-report`), so it need not wait for a new sync program.

## The head can be the author's own earlier text
m18, 29 December, 09:17: the hub had landed files for their author; the author's next edits had lost their base and looked like puts over a foreign head, though they were the next version. The present candidate holds them (safe, but a needless question). Rule: a head whose content this machine held at that path before is the base of what lies there now. Tests: head equal to an earlier local text, head equal to a text this machine never held, both with the edit older and younger than an hour.

## A manifest without its lock line (arrival pass on the hub, TypeScript)
29 December, 08:18: a `Cargo.toml` got two dependencies, the root `Cargo.lock` did not; every `--locked` build failed until 10:39. Within a minute after a `Cargo.toml` of a workspace arrives, compare its dependencies with the lock and name both files and the author. Working draft: `~/.local/share/semio/unsealed-2026-12-29/lock-check.ts`.

## A correct base proves nothing about the order
29 December, m18: 15 edits written before live's version went out naming that version as their base, because the register had taken the base from the arriving version while the file was kept. One broke every action in the store worker for 47 minutes. A kept file must keep the base it was written on; a put whose file is older than its named base is shown to its author. Test: kept file, newer head arrives, later sending: base is the old one, never the head.

## `repo replica confirm` wants the number it approves
Near miss on 29 December, 10:55: somebody called it like a check; without a path it would have approved about 300 paused deletions of the hub. Rule: without `--deletions=<n>` it only shows what waits (count, the first ten, since when, by whom held) and changes nothing; with another number than what waits it refuses; the approval holds for exactly the list that was shown. The same for the confirmation of a reset: its order already carries the count, the command must ask for it.

## The installed `repo` asks the holds before it starts anything in the background
29 December, 10:39 to 10:54: one direct call on the hub made the installed program start `repo run repo-mcp:install` six times; each ended only because memory was short. By reading, the install itself would have refused at its first step. But the program that STARTS it (`⌨️command/🛂️admission/🔁️reinstall`) knows no hold. Rule: before the background flight it reads `holds.json` of the checkout; `self-reinstall` or `native` held for this machine, or unreadable: no flight, one line that says why, nothing written. The variable `SEMIO_REPO_SELF_REINSTALL=off` stays as a second brake. Tests: held, released, unreadable, no checkout.

## "Live" events are judged by what the walks find, not by one marker file
**Measured by lean-builds, 29 December, g1-m10:** 237 of 240 file changes were not reported within 15 s; three minutes later the sync there called its event source "live". It proves the source with ONE marker file below `.git/objects` about once a minute, and only two misses in a row count as dead (`🏃️daemon/📡️tiers/🦀️.rs`, `🎣️tiers`). "Live" switches it from the quick look at recently written folders (`recentProvingMilliseconds`, 1.5 s) to the slow one (`recentLiveMilliseconds`, 30 s).
**Rule:** every look that finds an edit no event had named counts it as unreported, if the file is older than the time an event normally needs. One such find makes the source "unreliable": the quick look stays on, and the whole walk goes on at its quick pace. It is "live" again only after N looks in a row (proposal: 10) that found nothing unreported AND at least one edit that WAS reported; quiet time proves nothing. The marker file stays as the test for a source that is entirely dead. The attestation shows the state with the share of unreported edits of the last hour, so that the fleet sees it.
**Tests, first on paper:**
| Case | Today | Wanted |
|---|---|---|
| marker reported, 3 of 240 edits reported | live, slow look (**red**) | unreliable, quick look |
| marker reported, all edits reported | live | live |
| unreliable, then 10 looks without any edit at all | live | still unreliable |
| unreliable, then 10 looks, 5 edits, all reported | live | live |
| the edit is younger than the usual delay when the look comes | | not counted |
| the program writes the file itself (an apply) | | not counted |
| marker missed twice | dead | dead |
Vectors for the pure verdict (`eventSourceVerdict`: marker misses, unreported finds, reported finds, looks since), Python oracle, one daemon test with a watcher that drops 237 of 240 events.

## A confirmed reset leaves texts that nobody else has in their files
In the candidate a text on an old base, saved before the fleet's newest and before the order, is set back with a copy in `lost/` (limit named in `clash-rule-cases.md`). Rule: the follow asks before it applies during a reset whether the text on disk is known to journals or git; unknown: held in place and listed, "N set back, M kept". Needs follow and publish together and a count; mind the first join of an empty machine.

## A slow series of put-backs is seen as one
**Measured, 29 December:** on 17 December, 18:39 to 18:47, g1-m16 put 903 files back to texts of noon, base correctly named. From 15 to 21 December a version was replaced within a day by an older text 28,539 times; of the 1,174 such files outside norm that still stood so on live, 172 were losses of new work.
**Today and in the candidate:** three or more files put back within 2 seconds of each other are not sent, the fleet's text stays, one finding with the count. A slower series goes out file by file and nobody is told.
**Rule:** put-backs of a machine are counted over ten minutes; from 30 on, those not yet sent are held in place as ONE entry ("N files went back to texts of <time>: send, or take the fleet's?"). A single undo is sent at once, as today. Tests: 903 at half a second apart; 29; 30; a person who undoes five files by hand; the count survives a restart.

## The hub notices what it lacks
**First place in the next version, together with this:** the attestation carries `differs`: the number of paths whose text on disk is not the fleet's newest, whatever the reason (held clash, unsent, entry never applied), with up to ten names, oldest first. A machine that differs says so; "ok" with `differs` above zero is not shown as ok. Case of 29 December: g1-m07 kept its own text of a new file (`📬️archive-event.schema.json`) beside the fleet's for more than 75 minutes, ground "ok", queue 0: its program of 21 December puts the incoming text to `lost`, writes the fleet's version into its register, and so all sums match.
**Measured, 29 December:** the hub's live differed from the newest journal entry in 942 files, since 16 and 17 December, while its attestation said queue 0, unappliable 0, converged. Five workers asked for 40 of these files held the newest entry. The files on the hub were never written after 17 December, 12:27; no entry in its log of held ones. The cause is not known.
**Rule:** once a day, in small quiet steps (at most 500 paths a turn), every path's newest entry is compared with the machine's own list; a difference that is neither held, nor an unsent edit, nor deleted by the machine's ignore rules, is a finding with count, oldest entry and three examples, and it is counted in the attestation (`behindHeads`). Nothing is written over by it. Tests: an entry skipped on purpose by the fixture is found within one pass; held, unsent and ignored ones are not counted; a list of 400,000 paths costs no second copy in memory.
**First look for the cause:** the applier's rule against texts that return to an earlier version (the entries of 17 December, 18:39 to 18:47, all do), and whether a refusal there is written anywhere.

## Memory gate: a machine whose warden only observes (29 December)

- Today `🎫️gate/🚪️selection/policy.rs` holds heavy work under warn or critical pressure when the warden's state is missing, stale or not `enforce`. By reading; no case seen.
- Wanted: no hold on machines whose warden only observes; elsewhere a bound and a clear sentence. Red case first in the shared `🚪️selection/🧪️tests/🔣️.json`, then Rust and TypeScript together.

## A landing should be able to say "this is meant" (29 December)

- After a gap the sync sets back every file older than the gap that repeats an earlier fleet text. It did so to 80 of norm's files that were right. A landing by the hub's tool needs a mark that these texts are intended.

## The ten cases of the trial (29 December, 20:50, read from `base-trial.py`)

Real daemons of the program under test, two scratch machines, a scratch store, inside a sandbox. No older list was found. The "8 of 8 cases in scratch" of the rollout plan has nothing to do with this trial: it is the test of the small tool that pauses the healers for a machine, and it proves nothing about the new program (worker-readiness, 20:55).

| Case | What B does | Must hold |
|---|---|---|
| 1 | merges an incoming version with its own | B sends the merge on A's version |
| 2 | merges, then edits once more | the same |
| 3, 3b | keeps its own of the same line | sent on the original; no bouncing for 120 s |
| 4 | merges, is restarted before it sends | sent on A's version |
| 5a, 5b, 5c | an ordinary change, a new file, a deletion | sent and taken |
| 6a to 6e | an incoming version meets an unsent edit whose copy is stored, in five ways | the edit is kept or merged, never replaced |
| 7 | the store's seal cannot be read at the start | says so, sends nothing, sends afterwards |
| **10** | git gives no answer about the history | the edit and present new work leave; a leftover and a file deleted by the fleet stay and are named |

**Two more cases stand as engine tests, not yet in the trial with daemons** (29 December, 21:45; written into round 3, not compiled):

| Case | What happens | Must hold | Where from |
|---|---|---|---|
| **11** | the head a machine has already applied arrives once more, only its clock is newer | an unsent edit on top of it stays, also when its text was sent once before | g1-m17, 20:27:07; rule and vectors by "Fleet: fast landings and tests" |
| **12** | the register names a text no journal ever held, and an incoming version replaces it | a copy lies under `lost/` and is named; texts the fleet knows make no copy | read in the source by the same session, never seen in practice |

State before the two: `next-binary-rounds-before-case11/`. The TypeScript twin has case 11, not case 12.

The numbers 8 and 9 are not used: 5a, 5b and 5c count as three. The trial gives 15 result rows in all. **Case 10 has not run yet.**

## A new file must not wait for the committed history (29 December, trial case 10)

**What happened:** g1-m18 held back about 1,390 new files from 12:04 to 20:36, g1-m07 ten; both reported 0. Cause and setup: `case-new-file-held-back.md` in the shared notes (worker-readiness).

**Built on 29 December, 20:50, into `next-binary-rounds-stage` (round 3), by the main session's decision. Not compiled, not run;** only the vectors pass in Python (487, eight of them new). State before: `next-binary-rounds-before-case10/`.

1. **After two turns without git's answer a new file goes out** if no journal knows a deletion of its path and it was written after the newest commit of the machine. Decided by one pure function in Rust and TypeScript with common vectors (`UnansweredPutCase`, `historyHeldTurns`).
2. **Everything else waits and is named:** the finding `history-wait` has the number, the path that waits longest, since when, and the reason in English and German.
3. **If git says later that the history knew a sent name,** the finding `history-late` names it; nothing is taken back.
4. **Answers outlive a commit:** for a commit that follows the last one, only what it added is asked (`committed_between`); one that does not follow drops them all, as before.
5. **A test was changed on purpose:** `a_history_that_takes_longer_than_any_turn_holds_only_what_needs_it` asserted that new files wait without end; the reason stands in it.

**Two limits.** The time of change of a file can deceive: files a checkout or a copy writes anew look like present work; then finding 3 is the safety. And if git fails and a commit is made before it answers, a late answer about a sent name is not judged, because the commit may hold that very file.

## For the rollout: the healer part goes out with the program (29 December, 21:48)

Stage `healer-names-instead-of-sending-stage`, 20 files, by "Fleet: fast landings and tests". The healer no longer sends an unchanged text to all; it names machine, path, both contents and since when. It is the sending side of case 11.

- **These 20 files together or not at all, and only with the rollout.** They carry one Rust file and three schema files, which move the native digest of every machine. The schema alone would be a trap: the old program reads the missing `maximumAttempts` as 0 and answers "exhausted" to every finding (read, not tried).
- **Order:** `healer-check-before-replace-stage`, `mesh-41-2-stage`, then this one.
- **Compiled as a layer of its own over round 3,** so that a red test shows whose it is. Not compiled yet; its own tests outside live: 110 passed, 26 of them red without it.
- **After the landing every healer must be started once anew;** it reads its rules only at the start. Whether "check before replace" does that already, worker-readiness is asked.
- **The files first, the binary second.** On the restart for the new binary the helpers are handed over; the healer (`fleet-mesh`) is replaced only if the checksum of its entry file `🚑️healer/🟨️.mjs` in the machine's own folder differs at that moment (read in `🧷️sidecars/🚀️slots`, `claim`). If the binary comes first, the old healer stays until the next restart. So one start of the sync is enough, but only in this order.
- **Replaced (23:00):** the healer part is now `healer-that-never-harms-stage`, 33 files, alone on live's text; it replaces `healer-names-instead-of-sending-stage`. Three Rust files, none of them in round 3. If the compiler wants a change, name the line to "Fleet: fast landings and tests" instead of changing the stage.
- **How it goes out, in two steps** (with `one-machine-only.md`): first ONE machine by hand, not published, no source file on live; its healer keeps the old rules then. After the user's second yes: land the files on live, wait until every machine has them, then publish. The other machines take the program by themselves then, and their healer with it; on the first machine the healer needs one more start.

## Case 13: an edit of a left-over file brings it back to everybody (30 December, 01:20)

**Seen once.** The folder `🌎️hub/🧩️compositions/📕️norm/🧩️component` was gone from live on 29 December at 20:18 but still lay on g1-m07. At 21:55:27 a session there edited its `Cargo.toml`; the edit was sent like any other, and the file has stood on live since, alone, without the four files beside it. Three hours later g1-m21 wrote 14 members of the old norm composition, this one among them, into the hub's workspace, and Cargo refused the whole workspace until it was repaired at about 01:12.

- **Known:** journal of g1-m07, set `1798577726165-000000-g1-m07`, new text `7bd641f30962`, base `45fb298fafe3`. **Not known:** what took the folder from live; the journals of the last 14 days hold puts for the path and no delete.
- **Wanted (a proposal, nothing written):** before an edit of a path that live does not have is sent, ask whether the fleet let it go. If yes, hold the edit, keep its text and tell the author in English and German: "This file was removed for everybody on … Your edit is safe and has not been sent. Bring the file back, or move the edit to …?"
- **Not harmed by it:** a new file at a path nobody ever had goes out as before; an author who brings the file back on purpose needs one word, not a detour. Without a known deletion the edit goes out and the case is only named.
- **Trial:** two machines; one removes a folder for all, the other, still holding it, edits one file of it. Expected: live stays without it, the text is safe, the author is told once.

## A compile the queue refused is named as the first failure (30 December, 03:25, by "lean-builds")

Stage `refused-compile-is-named-stage`, checksum `7ec31c06b4056045`, 2 files, no Rust file. **It waits here because the native `repo` contains its schema:** `📜️run-record/🧬️schema/🔣️.json` is built into `📜️run-record/🦀️.rs`, so landing it changes the native source.

- **What it does:** the schema gets the kind "compiler admission" with its two line beginnings and the name of the unit. The tests for it landed on 22 December (`a654c062bcc`), the rule never did.
- **Until then two tests in `📜️run-record/🧪️tests/🟦️.ts` stay red on live.** They are explained; nobody needs to look for them.
- **Proven:** TypeScript 19 of 19 with it, 17 of 19 without. **Not run:** the Rust test over the same cases (`bounded_streams_preserve_the_shared_wire_outcomes` in `failure_scan.rs`); it should be red today and green with it.

## Goes with round 3: a test that can not run on live (30 December, 04:00)

`🔁️replica/🕳️blind-journal/🧪️tests/🟦️.test.ts` imports `contentRunsV1`. The module lost that function on 20 December at 19:32, so the whole test file fails to load, its other law included. Found by "Fleet: fast landings and tests". It lies below the sync program, so nothing of it lands before the user's yes.

- **The test follows the module; the function does not come back.** Nobody calls it on live, in round 3 or in the healer part. Its successor is `contentFirstSeenAtV1`, which `🔁️replica/🟦️.ts` uses (all read, not run).
- **Three lines change:** the import; the content of the last run is asked by `contentFirstSeenAtV1` and is still `hlc(2)`; and after the journal is damaged the answer **has no entry for the path** (`.has(path)` is false) instead of an error, because the new function answers nothing where the old one threw.
- **Not yet written into `next-binary-rounds-stage`,** which is closed; no Rust file and no schema is touched, so it can go as a small layer of its own.

## New arrivals overtake a running plan (30 December, 06:50, g1-m21)

**Seen:** g1-m21 had read the hub's new text of a tool file (`🧹️cleanup/🎛️command`, 57b0b1ec, sent 05:59:22) and still not written it at 06:49. It was working through a plan of 31,410 files, 17,963 done, about 3,050 a round.
- **Cause, read in the source of `d9a463a0f42`, inferred for this case:** `select_behind` takes up to 65,536 paths, newest first, and goes on from a cursor; an entry that arrives later has a smaller key than the cursor and is passed over until the plan is through (`🛬️engine-follow/🦀️.rs`, `if after… key <= *after { continue; }`).
- **Wanted:** every round first takes what arrived since the plan was made, in the order of publication and in marked sets whole, then goes on with the plan. The plan keeps a share of each round, so that it cannot starve. Belongs together with the receiver order noted on 29 December.
- **Tests:** a plan of 10,000 old files, one new file arrives in the middle: written in the next round; new files without end: the plan still ends; restart in the middle: nothing twice, nothing skipped.

## Four points in one place (main session, 30 December, 07:22)

1. **The journals are read once a round at most and kept.** Worker-readiness, measured in the logs: 75 to 85 % of the slow rounds on m03, m15 and m18 go into `publish`, with 0 to 17 files sent. By the source of 21 December one waiting file makes the program read all journals (379 MB) again in every round. Round 3 has a kept index in `📜️engine-history` that reads only what was added; never compiled in this form. `stored_shas` is only defined there and called by nobody in the replica folder: it can probably go.
2. **Git's question only for the files concerned.** In the text of live; no machine runs it.
3. **New arrivals overtake a running plan.** See above.
4. **Git objects are left out of the journals,** 45 % of the entries, if the user says yes to question 14.

## Memory, to be decided for round 3 or 4 (main session, 30 December, 07:30; not looked at yet)

From `sync-memory-2026-12-30.md` (ticket SATURATE…), calculated from the source: the kept index of round 3 costs about 370 MB for as long as the program runs; dropping old deletions of git objects saves about 370 MB (under 100 lines); saving the state straight from the tables lowers the peak by 1.0 to 1.3 GB (150 to 250 lines). Questions: is a compact form of the index a small change; do the two savings fit without delaying the first compile; what is missing for a scratch compile on g1-m21 (82 GiB free) without touching its sync? Order: after m08's list, the slow machines and m22.

## When does an EDIT wait for git too? (30 December, 11:05, read in the installed source of commit d9a463a0f42, `📮️publish/🦀️.rs` lines 398 to 430)

- An edit whose base the machine knows does not ask git. The 10-second question is asked only when the file has **no base** in the machine's register.
- **A file that another machine published first counts as such,** also when that other machine is our hub and only brought the author's own new file. Then git is asked for the versions of that one path, inside the same 10 seconds that the question for all names of the history has already used up. No time left means "retry", every round. That fits the waiting edits on files the hub brought: 24 of 25 on g1-m18, 37 of 54 on g1-m21, 14 of 21 on g1-m15.
- After "resumed", an older write only needs extra proof when its content is an earlier version of the head (a revert). So the resumes on g1-m10 do not explain its waiting edits.
- **Still open:** 63 of the 93 edits on g1-m10 are on files it sent last itself. They should have a base. Why they wait is not explained.
- **For the next version:** a path that the hub's entry gave a head to and whose text on disk was that text before the edit has a base: that head. No question to git is needed.

## The list of file events has no upper limit (worker-readiness, 30 December, 23:36; not urgent)
`👁️watcher/🍎️fsevents/🦀️.rs`: the receiving function adds every event to a list in memory until the round takes it. In a round of several minutes with many events this list grows without a bound. Cure: above a bound, drop the list and put one "overflow" in its place; the program already answers that with a scan. Read, not measured.

- **Warden source list (31 December, from worker-readiness):** add `../🧩️fleet-roles/🧬️schema/🔣️.json` to `Sources` in `🛡️warden/🧬️schema/🔣️.json`, and name the role rows in the description of `Other`. Only after `roles-say-their-memory-stage` is live. Kept out of that stage because native programs embed this schema.

## One landing arrives in parts (31 December, 02:36; wish of lean-builds and the main session, taken up HERE only)

- **What happened:** at 02:21 a landing of three program files reached g1-m10 in part: the changed gate was there, its new words file was not. It was taken back at 02:29. On 30 December g1-m02 missed one export in the same way.
- **Wanted:** a machine applies the files of one landing together, or holds the changed ones back until the new ones that came with them are there.
- **What the source has already** (read, not tried; `🛬️engine-follow/🧳️sets/🦀️.rs`): a set whose members are all ready is committed with one atomic swap; nothing of a set lands before its author has marked it complete. Three ways out of it: a member in conflict LEAVES the set and is applied alone; a set older than the horizon is released; a file whose put carries no set mark is not in one.
- **So first the question, before any code:** why did the set not hold tonight? Look up the events of the landing of 02:21 in the hub's journal: do its puts carry one set id, or none? The hub runs an older program (`b39454b6`) and the machine the one of 21 December. Then g1-m10's own record of the set.
- **Rule for a member that cannot be applied** (the machine holds its own version): proposal of lean-builds: hold the whole set back and name it. That changes today's rule "a conflicting member leaves the set". It needs a bound, because one unsent edit would otherwise keep a whole landing away from that machine.
- **A machine far behind does not wait for ever:** today's horizon does that; it must say so when it releases a set.
- **Until then:** landing in steps by hand, named by `landing-steps.py` (beside `stage-reach.py`).
- **Not in the speed program A.** The next release after it at the earliest.

**Looked up by lean-builds (31 December, 02:45), in the hub's own journal (`origins/g1-server/segments`, last segment).** The landing did NOT carry one set. Its three program files left the hub in three puts within six seconds:

| Put at | File below `🌡️host-capacity/` | Set |
|---|---|---|
| 02:21:42 | `⛓️hold-and-wait/📖️texts/🔣️.json` (new) | `1798680098229-000000-g1-server`, size 9 |
| 02:21:48 | `🎫️gate/🟦️.ts` (changed) | none |
| 02:21:48 | `⛓️hold-and-wait/🟦️.ts` (changed) | `1798680108693-000000-g1-server`, size 3 |

So the first question is answered as far as the journal goes: the sets follow the publisher's rounds, not the landing, and one file had none. A receiver could not know that the three belong together, whatever its rule. Which files are the other members of the two sets, and why the gate had none, I have not looked at. The way back was two single puts without a set (02:29:12 gate, 02:31:22 hold-and-wait).
