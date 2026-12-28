# New binary for the file sync: a decision for the user

27 December 2026, 15:25, version 9 (new: the hub has the same fault with new files; what the stuck workers spend their time on; the state of `held-base-stage`). Replaces all earlier ones. Nothing has been built or installed.

**First of all: the hold on native installs does not stop a published binary today.** The programs that run on the machines are older than the hold and do not read it. My proposal: publish nothing until every machine runs the new binary, and install that one by hand, machine by machine.

| What would stop a published binary | Effect | Risk |
|---|---|---|
| **Not publishing (proposed)** | Without a record in the store nobody approves and nobody takes it | Rests on everybody keeping to it |
| Making the folder `v1/native` in the store read-only until the rollout is over | Nobody can publish or approve by mistake | An installation that wants to publish fails; must be undone later. Not tested. |
| Removing the approval of a published binary | Not enough: a machine that runs it healthily for 30 minutes approves it again | Looks safe and is not |
| Updating the start program first | Not enough: the old daemon also looks for new binaries by itself | Changes every machine and does not close the gap |

**Recommendation:** install a binary built from the source as it is live today, on one worker first. Leave my larger change (change sets) for a second binary.

## Why
New files stay on the machine where they were written, while the files that import them leave. For each new file the sync asks the git history whether it is an old version coming back.
- The installed binary reads the whole history for that and stops after 10 seconds. A blocker of 23 December describes this and measured 24 seconds; today the same query was not finished after 100 seconds on the busy hub. It then tries again, without end.
- The live source asks only about the files concerned. Measured on the hub today with the same git query: 1 file 0.4 s, 140 files 3.0 s. The limit stays at 10 seconds and the check stays in place.

**The hub has the same fault.** At 14:55 a change with 57 new files went live on the hub. 19 of them left bit by bit within 18 minutes. The other 38 left only after they were written again with the same content at 15:15. For 20 minutes the workers had files that import something they did not have. Until a new binary runs, the tools on the hub therefore write new files first, wait until each is in the journal, and only then write the changed ones.

**The same fault stops the workers from receiving.** On five workers 86 to 97 % of the time goes into trying to publish files that never leave; taking in changes gets 1 to 4 %. They are one to three hours behind and then change outdated files. Details: `one-turn.md` in the ticket EVERY-WORKER-READY-AND-SELF-HEALING. For the binary this means: a file that fails the history check has to wait before the next try, and changes should be taken in before publishing. Neither binary has that yet.

Cost so far today: about 230 files restored by hand and 19 local versions replaced while doing so (all 19 saved). Between about 05:30 and 06:33 another 83 files went missing on live. The tool stop from 06:23 to 06:25 does not belong in this count: a wrong fix of mine caused it.

## What changes
| | Binary 1: live source | Binary 2: plus `set-engine-stage` |
|---|---|---|
| New files leave | yes, expected | yes |
| A long send pass saves its progress in between | yes (g1-m10's change) | yes |
| An incoming version never replaces unpublished work | no | yes |
| A set arrives whole or not at all | partly | yes |
| Code | on live, nothing to land | 47 files, never compiled |

## Tested and not tested
**Tested on the hub, scratch folders only**
- Duration of the git query, under load.
- The two installed binaries side by side, `fb1d489b` and `b39454b6`: new file, edit and delete in both directions, each within about 1 second (the first new file took 8.5).
- One machine changed from `b39454b6` to `fb1d489b` and back on the same state. Files written shortly before and during the change arrived, a deleted file stayed deleted, both trees were equal at the end.
- `b39454b6` put in place by hand: self-check passed, 4 seconds, 100 MB of memory.

**Not run:** compiling binary 1, its Rust tests and self-check, the same tests with binary 1, the query on a worker, a change of the running daemon under its real supervisor.

## Important: the hold does not protect the machines today
The hold on native installs is newer than what runs on the machines. The installed start program (version 57 on the hub and on 16 of the 17 workers that answered, 58 on g1-m03, which I have not looked into) and the two daemon binaries contain no code that reads it. By the code they also take over every approved binary from the store by themselves.

**Shown on scratch today (07:10 to 07:57)** with two daemons `fb1d489b`, installed as on the workers, hold file present:
- Only sealed: nobody took the other binary in 38 minutes.
- Published: the binary a daemon was running approved itself after 32 minutes.
- Published but not approved: nobody took it in 7 minutes.
- Approved: both daemons took it within about 2 minutes, although the hold file was there.
- Not part of the test: the start program.

So **publishing would spread the new binary to the other machines about 30 minutes later, although the hold is on.** That is why nothing is published during the trial.

## The trial on one worker
1. **Before:** compare the worker's unsent files with all other machines, copy both old binaries to a second place, let somebody sit at the worker's screen.
2. **Seal** the new binary in the store. Without a seal the daemon only receives and sends nothing (seen on scratch). **A seal alone can also spread, to daemons of an older design:** they fetch a sealed binary by its source digest. 15 of the 17 workers that answered run `fb1d489b`, which leaves a sealed binary alone (shown on scratch). g1-m12 (`1a3ad2ef`) and g1-m16 (`bffcd01e`) run other daemons, and five machines did not answer (g1-m04, m05, m09, m13 and the retired m19). These seven must be checked, or be off, before anything is sealed.
3. **Install by hand** on the worker, in the repository: `node "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs" stage-native --binary <new file>`. It refuses a binary that fails its self-check.
4. **Watch for one hour** (next section).

**Does the hold have to be released? No, and it should stay as it is.** `stage-native` does not ask the hold; the rule says that a person's explicit command is never held. For that reason nobody but the user may decide this: the yes must cover exactly this one command, on this one worker, with this one file. Releasing the worker in the hold list would allow more, namely the automatic preparation of native builds there.

## How we notice trouble within the hour
`trial-watch.py` (in the ticket folder) asks the worker every 2 minutes from the hub and only reads. After three bad answers in a row it prints GO BACK. One round was tried on g1-m15 today.

| Trouble | Sign |
|---|---|
| macOS asks for a permission | The dialog on the worker's screen. The watcher can only show the result: no answer, or the daemon is silent or not ready. |
| Frozen services | The machine does not answer three times in a row |
| Daemon silent or dead | Heartbeat older than 60 seconds, or no process |
| Files replaced | The number of replaced copies kept on the worker rises. In addition: one test file changed on both sides, checked by hand after 5 minutes. |
| Deleted files return | A test file deleted before the change must stay away |

## Going back
Whoever sits at the worker does it, in the repository. If the screen no longer reacts, restart the Mac first.
1. `node "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs" stage-native --binary <old file>`: the answer must be `"action":"staged"`.
2. `repo replica status --local`: must say ready and name the old binary.

- Old file for workers: `/Users/Shared/semio-store/v1/native/darwin-aarch64/001797831175781-fb1d489bee6b1ff4/repo` on the hub. Copy it to the worker before the trial. g1-m16 runs another binary (`bffcd01e`), so it is not a candidate.
- **Do not rely on `withdraw`.** It returns only to approved binaries younger than 7 days, and the only one, `fb1d489b`, is too old from 28 December, 06:32.
- Files already sent stay sent. Going back stops new files again.

**The hub** goes back to `b39454b6` with the same two commands and the file `…/001797772901648-b39454b64376090b/repo` (first check that its sha256 starts with `b39454b64376090b`, and that `/Users/Shared/semio-store/v1/bootstrap/code/8c3af72f…/sealed.json` exists). The placing is tested in a scratch folder. **Not tested: the change of the running daemon on the hub.** Therefore the hub goes last.

## After a good trial: in groups, without a change to the code
Self-approval cannot be limited on machines that run the old programs, because the limit would have to be in exactly those programs. So the groups go by hand too:
1. Install with `stage-native` on 3 workers, watch for a day, then on the others, then on the hub. Each group needs its own yes.
2. Publish only when every machine runs the new binary. Then the publication changes nothing any more.
3. For the following binaries the hold works by itself: the live source reads it, so machines are released group by group in the hold list. This is read from the code. The start program has to be updated from 57 as well, or it keeps ignoring the hold.

A small change would help, but is not needed now: a published binary approves itself only when its record says so.

## What can go wrong
- **A wave at the start:** everything the machine held back leaves at once. If two machines have the same new file with different content, the later one can win. 14 such files are known (`rival-versions-decision.md`); there may be more.
- **It does not help on a worker** if git is much slower there. The trial shows this.
- **Earlier attempt:** binary `be2ef157` of 22 December was withdrawn ("trial ended; install A replaces it"). The record gives no technical reason.

## Neither new binary fixes this yet: held versions come back through the next edit

Found on 27 December, 12:00 to 12:20. The daemon holds a version that was written on an outdated base. When somebody edits that held version further, the result is accepted and replaces the newer work.

**Two cases today, from the journals (times are local):**

| Time | Journal line | Machine | Base → content | On the hub |
|---|---|---|---|---|
| 06:30:31 | `g1-m10` segment 31, line 2743 | g1-m10 | a0a80b56 → 77be19c7 | current |
| 07:40:31 | `g1-m18` segment 8, line 2678 | g1-m18 | a0a80b56 → ae0313fb | **held** at 07:41:11, `stale-writer` |
| 08:42:11 | `g1-server` segment 1519, line 3826 | hub, merge | 77be19c7 → 53ac88b9 | current |
| 12:07:37 | `g1-m21` segment 2, line 787 | g1-m21 | ae0313fb → 896bf5b1 | **accepted**, the merge is gone |

That was `🧭️input-funnel/🟦️.ts`. The second is `🛰️remote-operation/🧬️schema/🔣️.json`:

| Time | Journal line | Machine | Base → content | On the hub |
|---|---|---|---|---|
| 10:51:42 | `g1-server` segment 1520, line 174 | hub, landing 5a8 | 5456297b → e5ff9ba0 | current |
| 11:28:22 | `g1-m15` segment 40, line 249 | g1-m15 | 5456297b → 623376ef | **held** at 11:28:53, `stale-writer` |
| 11:41:52 | `g1-m15` segment 40, line 260 | g1-m15 | 623376ef → 0498e034 | **accepted**, `replica-behind` gone |
| 12:00:02 | `g1-server` segment 1520, line 579 | hub, repair | 0498e034 → 25cb277a | current |

**How often:** in the journal files still being written in the last 30 hours, 69 versions were built on one that the hub had held as `stale-writer`, the oldest from 20 December. 68 of them are not in the part of the hold list I read (its last 40 MB), so they were accepted. Not every one of them lost lines.

**The check that lets it through:** `hold_stale_puts` in `⚙️engine/🦀️.rs` (line 717) asks `stale_writer_holds` in `🎣️tiers/🦀️.rs` (line 571). That holds a version only if its base is in the list of earlier contents of the file. A held version never enters that list, so a version built on it has an *unknown* base, not an *old* one, and unknown bases pass.

| Version | Fixed there? |
|---|---|
| Installed today | No. Its source was not read; its behaviour matches in both cases. |
| Live source, and binary 1 built from it | No |
| Binary 2 (`set-engine-stage`) | No; the two places are the same as on live. The repair has to be added. |

**Repair (see `held-base-stage` below):** a version whose base is a held version of the same file is judged by the base of that held version, so the whole line stays held until it contains the current one. Rust and the TypeScript twin, with both tables above as the test.

**A second loss, only later: the hub takes a held version by itself after 6 hours** (`release_stale_holds`, `holdReleaseSeconds` 21600), if nothing newer has been sent for the file. Nothing is merged then. On 27 December 17 versions were waiting for that; each would have taken 1 to 71 newer lines from live. Confirmed the other way round: after a merge of `BlockListHost` was published at 12:31:38, the hold was gone at once. **Seen in real operation on 27 December:** the held `live-catalog/👓️.ts` (bb57d015, g1-m18, 07:08:41) was due at 13:08:41; at 13:09:30 it left the hold list, at 13:09:42 it was on live in place of b4be2bbd. No line in the hub's journal, and none in its log that names the file. Nothing was lost only because both versions held the same code.

**A third loss that no check of the base can catch: the right base, but old content.** On 27 December, 12:17:34, g1-m11 sent `🌐️World3dHost/🟦️.tsx` (40a6b9a6) with the hub's version of 09:17 (c44ddaa0) as its base, which was correct. The content was an older state with two new lines: the progress and cancel display for picture export was gone, and a function was back that live no longer had. How it came about on g1-m11 is not known. Only a comparison of the lines shows this; the alarm below does it.

**Now written, not compiled:** `held-base-stage` (Rust and TypeScript) closes the first two. A version or a delete on a held base is held; an unknown base is accepted and reported; a held version is released only when it carries every change of the current one, never by age alone. The price: a machine that judged differently from the others stays different until somebody merges.

**Until then, outside the program:** `lost-merge-alarm.py` in this ticket reads the journals and the hold list every 30 seconds and compares with live. It raises the alarm when lines of a hub merge are gone from live, or lines are gone because a version was built on a held one. It also reports each held version with the time the hub would take it. It only reports, it prevents nothing. It keeps its state, so it can be started again without a gap: `python3 -I lost-merge-alarm.py --watch`.

**State of the repair (`held-base-stage`), 15:25: not ready.** It compiles. In the first full run 259 of the engine's scenario tests passed and 3 failed; a speed test failed as well. One failure was a real mistake in the rule: a complete merge would have stayed held for ever. It is corrected, but not compiled again yet. The other three may come from the load on the hub; they run again beside the unchanged code as a control. Binary 1 is built without this repair.

## The two reasons behind the hold
**macOS asks for a permission ("grant")**
- Known: on 22 December workers hung for hours until somebody answered a macOS dialog about the Documents folder or the network volume.
- Known: on the hub this stopped once everything started through `SemioFleetHost.app`.
- Known since today: on the workers I asked (m15, m18, m20, m21, m22) the sync service starts through `/bin/sh`, not through that app. So the dialog is possible there, and somebody has to be at the screen.
- Likely, not proven: replacing a program makes macOS ask again.

**Frozen services ("daemon-freeze")**
- Known: freezes happened at the same time as starts of freshly signed programs. No cause is proven.
- Against it: the daemon on g1-m08 froze on 22 December without such a start; a hanging permission question and heavy disk work came before.

## The user decides
1. May binary 1, once built and tested, be sealed in the store and installed on one worker with the one command above?
2. On g1-m21, as proposed by the main session? When can somebody be at its screen for an hour?

## The start program: `entry-guard-stage` (17:33)

**It must not go live before the trial.** By `publish-gate-2.md` every machine whose checkout receives the file installs a higher version by itself, at the daemon's start and then hourly. Putting it live is the installation, on all machines.

- **Number 59.** g1-m03 already runs a 58, and `promote-hold-stage` claims 58 too: a machine with 58 would answer `refused-same-version` to another 58. The two stages share four files and merge with one conflict, the number itself. They should go together, with one number above 58.
- **It brings along what 57 on live has and the installed 57 lacks:** the check of the hold on native installs. That is wanted, but it is part of the effect.
- **The start race, from the log (UTC, 27 December):** the watchdog ended the daemon at 11:27:13, then process 73160 held the lock, and the service started again at 11:27:49, 11:28:47 and 11:29:34. The native daemon answers 75 ("start again at once") for "lock held", everything else uses 74 ("wait"). Inferred: 73160 was the accidentally started second daemon. Not known: why it survived the requests to end.
- **Not run:** all TypeScript and Rust tests, the type check. Run: the syntax check and the Python oracle.

## Puts without a base: not caught yet (18:05)

`held-base-stage` lets them through: `stale_writer_verdict` answers `apply` when the base is missing, and an unknown base is applied and only reported.

**Measured** by replaying all journals, last 7 days, ticket files and code alike (`baseless.py`):

| Puts | Number |
|---|---|
| without a base | 28,596 |
| of these, for a new path | 27,046 |
| of these, over a different content | 813 (66 on 27 December until 18:01) |
| of the newest 600 with new content over another machine's version: drop lines of that version | 418 |
| of the same 600: drop no line | 182 |

A dropped line is not always a loss: an author who had seen the version may have removed it on purpose. Without a base nobody can tell.

**The rule to add,** for a missing and for an unknown base alike, when the path has a different content:

1. Every line of the head is in the new content, in the same order: apply. Nothing can be lost.
2. Otherwise: hold it, with the reason `no-base` or `unknown-base`. It is released when a later version of the same line carries the whole head, or by hand after a merge.
3. New paths, the same content, and paths after a delete stay as they are.

**What it costs:** by these numbers about 60 to 70 held versions per 100 such puts, today that would have been about 45. They have to be merged by somebody.

The stage is with lean-builds for compiling; the rule goes in when it reports.

## What the change to start program 59 does to a machine (20:03)

`entry-guard-stage` must not go live before the user's yes: landing installs it on every machine and restarts the daemon there.

**1. Time without the daemon: 46 seconds, measured once,** on the hub, at the change to 57 on 22 December (UTC): 05:33:38.6 the daemon is told to stop, 05:33:58 the boot stage has ended, 05:34:24.5 the new daemon says it has started. The first loop turn then took 56.5 s, so syncing was back after about 1 min 42 s. Up to 20 s of that is the grace period for stopping. Not measured on a worker; a loaded one can take longer. A machine installs at the daemon's start or at the hourly check and restarts within about a minute after it, so not all at the same moment.

**2. What is cut off, by reading:**

- The sync turn that is running. The daemon gets SIGTERM and 20 s; what is not sent by then is sent after the start.
- The helpers `fleet-mesh`, `fleet-host`, `fleet-power`, `compile-health`: they end with the daemon and start again. A machine call that is running at that moment fails.
- Not the helpers `build-agent`, `build-scheduler`, `build-cache`: the topology marks them as outliving the daemon, and the next daemon takes them over. So running remote builds should go on. Not tested by me with a real build.
- A local build that holds a lease is no child of the daemon and is not ended by it. By reading only.

**3. If 59 does not start:**

- Before it is written, the new program must pass its own self-test; if that fails, the installed one stays. This is tested.
- If it ends within 20 s of its start, the wrapper tries every runtime and then `boot.prev.mjs`. By reading. There is a test for a start that hangs; I found none in which a real new program crashes and the previous one takes over.
- **Gap: if it ends later than 20 s after its start, there is no way back by itself.** The wrapper ends, the service starts it again, and it begins with 59 again.
- **Gap: a program that runs but behaves wrongly is never taken back by itself,** and a lower version number is refused. The way back is a new version, 60, with the old content.

**What stands in which version of the start program:**

| Version | Where | Content |
|---|---|---|
| 57, installed | the hub and 16 of 17 workers that answered in the morning | without any check of the hold on native installs |
| 57, on live | shared version since 27 December | the same number, but with that check in three places: it takes effect only with a higher number |
| 58 | `promote-hold-stage`, not live, from 07:43 | every approval of a native binary asks the holds itself |
| 58 | installed on g1-m03 in the morning | unknown: g1-m03 refuses reads, and no journal ever held a 58 |
| 59 | `entry-guard-stage`, not live | no default command; `run` refuses a foreign checkout or folder; restoring the gate in a file of its own; one start after a watchdog kill; plus the check that live's 57 has |

**Held versions survive the restart:** they stand in `.cache/f/boot/stale-holds.json`. The installed daemon binary has no knowledge of held bases, before or after; that comes only with `held-base-stage`.

## The way back: `ONLY-IF-59-FAILS-start-program-60-stage` (20:10)

**Do not land it unless 59 fails.** It is the start program that has been installed since 22 December, unchanged except for its number, 60, and the installed wrapper `boot.sh`. So it goes back to a state that ran for five days, including that state's missing check of the hold on native installs. Only parsed, not run.

**Does 60 reach a machine on which 59 runs badly?** By reading, over three ways; none of them tried:

1. The daemon syncs and installs from its own checkout, at its start and hourly. Works only if the daemon still syncs.
2. The start program itself looks at the pinned snapshot in the store every 5 minutes and installs a higher version without the checkout. Works if 59's loop runs and its daemon got ready.
3. A neighbour machine sends the pinned snapshot over the machine service, which is a service of its own and does not hang on the daemon (`adopt-code` of the healer: a peer with a lower start program than the pinned one).

Ways 2 and 3 need a sealed, pinned snapshot that contains 60. Making one is a publication, so it needs the user's yes as well, best in the same question. If 59 never gets ready and way 3 fails too, a person has to go to the machine.

**59 also brings live's newer wrapper `boot.sh`:** it checks the macOS folder permission by the signature of the launcher, no longer by the checksum of the file. On the hub the stored marker fits the new check (678f437f) and not the old one, so no new permission question is to be expected there. On the workers: not looked at.

## Changed at 20:25, by the main session's decision (passed on by lean-builds)

- **59 comes with the installed `boot.sh`** (3cd1f7b3) and the launcher test that was sent in the same second with it (4cde244e). What is said above about 59 bringing a newer wrapper no longer holds.
- **The newer wrapper is kept** as `LATER-launcher-identity-wrapper-stage` (a5bc3d80 with its test 3753e579, g1-m22, 22 December). It needs the user's yes and a higher number again.
- **The way back has no number in its name any more:** `WAY-BACK-from-the-new-start-program-stage`. `make-way-back.py` makes it anew and takes the number one above the highest that is installed on the hub, on live or in a stage; now that is 60. **Run it again right before it is needed.** It does not know what is installed on the workers. It no longer contains `boot.sh`, because 59 has the same one.
- **Open, for 60 or later:** the hold `native` does not stop an install although it says so. Live's 57 has the check, so 59 brings it; whether that check covers every way is not proven.

## Turned back at 20:29, by the main session

- **59 comes WITH live's newer `boot.sh`** (a5bc3d80, g1-m22) and its test. The section "Changed at 20:25" no longer holds for the first two points. The trial on one worker shows what the new check of the folder permission does.
- g1-m22's text is kept in `SAFETY-COPY-newer-boot-sh-stage`, equal to live, not to be landed.
- So the way back contains the installed `boot.sh` again, beside the program of 22 December.
