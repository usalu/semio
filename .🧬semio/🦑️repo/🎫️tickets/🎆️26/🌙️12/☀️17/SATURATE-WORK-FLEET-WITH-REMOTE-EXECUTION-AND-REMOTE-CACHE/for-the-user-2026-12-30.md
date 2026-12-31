# ☀️ Your decisions, 30 December 2026

Draft of 04:20. It is brought up to date before 08:00. Every point says what I recommend and what happens if you do nothing. A short answer such as "1 yes, 3 no" is enough.

## PLEASE READ BEFORE YOU RESTART A MAC (31 December, 00:34)

- **Please do not restart the hub (g1-server), or g1-m01, m02, m06, m11, m12, m17, m20 or m22, without telling us first.** If one of them must be restarted, say so in the chat; we prepare it.
- **Why:** these eight Macs receive files but send none at the moment, and they hold thousands of old unsent files. By our reading of the code, their sync decides this only when it starts. After a restart seven of them would probably begin to send. A restart of the hub, or the shared store being away for about 10 minutes, restarts the sync on all Macs.
- **What would happen:** within about 5 to 8 minutes the Mac begins to send. Seen on two others: g1-m03 sent 16 files in the first ten minutes and 3,832 in a day, g1-m15 10 and 1,349. In that day m03 wrote 19 files and m15 30 over another Mac's text that they had not had; 17 files from m03 and 2 from m15 were old versions coming back (on m15 `Cargo.lock`, after two minutes). It is a stream, not a flood, but a few files can do real harm early. More may leave at once if Git answers quickly.
- **What we have done:** two alarms watch the eight. If one begins to send, we switch off the sync on exactly that Mac at once; nothing on it is lost, but it then gets no changes either.
- **If you do nothing:** everything stays as it is. The new sync program we are working on holds such files back by itself.

## MOST URGENT: may we pause the sync on g1-m08? (30 December, 07:12)

- **What is wrong:** g1-m08 has an unfinished reset. When it has caught up with the others, the reset ends by itself and it starts to send. By our reading 1,828 texts would then replace different ones on all Macs (631 of them our tools), and about 3,630 new files on g1-m08 would move to its folder `lost`. (Counted 30 December, 07:25; the 20,000 written here before were all its texts, most of them equal to the shared ones.) At 07:11 it had 291 of 28,656 changes left to take in; the other conditions are nearly met: it has read everything from the other Macs except the last seconds of those that are sending. One quiet moment is most likely harmless; several quiet minutes are not, because g1-m08 first walks through its whole folder, a piece in each quiet round. How far it has come we cannot see.
- **What to do**, on the hub:

```bash
repo fleet mesh call g1-m08 sync-off
```

- **What it does:** it writes one small file on g1-m08. Its sync then neither sends nor receives. Nothing restarts, and it survives a restart.
- **What it costs:** g1-m08 gets no changes from the others until we have brought its work in. **Do not turn it on again with `sync-on` before we say so:** the old reset would go on where it stopped, and the same danger would be back at once.
- **What you see:** the answer contains `"was": "on"`: it was on and is off now. On g1-m08 itself nothing changes on the screen. To check: `repo fleet mesh call g1-m08 status` shows sync with `enabled` false.
- **If you do nothing:** an alarm rings at its first file, and a repair is ready that puts the newer texts back. All 1,828 of them and the new files we know are saved. In between, all Macs would work with old texts for a while.
- **Also on g1-m08 (22:12):** it does not report ready, because one step (`native`) waits for a macOS permission that is held back until you release it. It was so before tonight's landing too. Nothing to do now; it belongs to the decision about the native programs.

## First, because it slows everything down

### 1. Restart the file watcher on the hub

**DONE on the hub, 30 December, 15:01, thank you.** Swap went from 48 GB to 4, free disk from 31 to 73 GiB, and Git answers again. On g1-m15 it is also large (5.0 GB at 23:30); we look for a way from our side, nothing for you to do there; on g1-m10 it had shrunk by itself to 4.2 GB when the ChatGPT app was closed.

- **What is wrong:** three system services hold about 52 GB of memory on a Mac with 32 GB: the file watcher `fseventsd` 34 GB, Spotlight 10 GB, the network extension service 8 GB (03:42). The rest goes to disk as swap, 26.8 GB so far.
- **New at 11:22, Git hangs on the hub:** every Git command that asks Git's file monitor waits without end (GitKraken too: 11 of its calls hung at 11:18). I ended the stuck monitor; the new one hangs the same way, so the likely cause is `fseventsd`, which feeds it. Our sessions go around it; GitKraken cannot.
- **What you notice:** checks and type checks find no room, and the store throws away results that your machines could use again.
- **What to do:** any time now, no need to ask first (updated 11:12). In a terminal on the hub, with your password; macOS starts both services again by itself:

```bash
sudo killall fseventsd mds_stores
```

- **Seen on two workers as well, nothing for you to do:** the file watcher held 23.5 GB on g1-m10 (11:25; it had shrunk by itself to 4.2 GB when the ChatGPT app was closed) and holds 5.0 GB on g1-m15 (23:30). On g1-m15 this keeps our tools from renewing themselves. We look for a way from our side.
- **NOT NOW (added 05:57): do not restart the whole hub.** When the shared store is away for 10 minutes, the six Macs of point 5a restart their sync by themselves, and old texts could go out. First their work must be saved. The restart of `fseventsd` alone does not touch the store.
- **Later, only if that is not enough:** restart the whole hub, but never without pausing the healers first. All machines lose the store for about half an hour, and the healers may then reset machines by mistake. The steps are in `for-the-user-restart-2026-12-29.md` (ticket `FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS`), section B.
- **If you do nothing:** the services keep growing. From 20 GiB of free disk an emergency plan starts.

### 1b. May the old Docker data on the hub go? (about 70 GiB; new 30 December, 14:59)

**Less urgent since 15:03:** 73 GiB are free now, so the cache's limit is about 50 GiB already. It would still be the reserve for the next shortage.

- **Why it matters for every build:** the shared cache keeps as much as the hub's free disk allows. It held 167,000 results on 29 December at noon, under 5,000 four hours later, and about 3,000 last night, when the disk was nearly full. Now it is at about 19,000. What it forgets, all your Macs compile again.
- **What it would buy (computed with the cache's own rule, 14:58, 31 GiB free):** 70 GiB more free disk raises the cache's limit from 10 to 60 GiB, as on 28 December, when it held about 100,000 results. Already 10 GiB more would double it to 20.
- **What it is:** Docker's one large data file on this Mac, unchanged since November. It holds all Docker images, containers and volumes there. If one of the volumes holds data you still need, say no or save it first; we cannot look inside without starting Docker.
- **How:** in Docker Desktop, Troubleshoot, "Clean / Purge data"; or tell us "yes, Docker", and we remove exactly this file. It cannot be undone.

### 2. May the hub's helper stop sending old lists?

- **What is wrong:** when a machine does not keep up, mostly g1-m05, the hub's helper sends unchanged files again to all machines. That replaces edits that have not been sent yet. Every replaced edit is saved, but some have to be joined by hand and wait until then, for example 44 lines of Remodeling and Lowpoly.
- **What to do:** land `sweep-passes-over-the-deaf-stage` (2 files) and restart the helper `fleet-mesh` once. It then leaves out machines that are silent or have their sync paused. 21 of 22 test runs were green.
- **What stays:** a machine that is only behind still causes some resending. The main source is gone, not every one.
- **Recommendation:** yes. The two files belong to the healer, and our rule is that nothing of the healer goes live before all machines are copied. This would be an exception; by reading we see no harm in it, because it only asks fewer machines.

### 2b. May the starter archive for new Macs be built at night only? (new 30 December, 15:41)

- **What is wrong (corrected 16:55):** the hub's relay (a different helper from question 2) builds a complete archive for Macs that JOIN the fleet: the whole git history (6.15 GB) and 1.36 million entries. Nobody joins at present. It does NOT build every hour, as we wrote before: it needs about 65 GB of free disk and otherwise only looks again once a minute. Today at 15:04 there was room for the first time; that build was cut off at 16:22, when our own memory guard stopped the relay (corrected 18:46: 4,295 MB against its limit of 4,096 MB; that the archive build made it grow is likely, not proven). So there is no finished archive. The same guard stopped the relay 74 more times since 29 December, nearly always when it was small, because it runs without a booking; that is being repaired separately.
- **What it costs:** a build takes well over an hour of heavy disk work, in the middle of the working day whenever 65 GB happen to be free. During the one of today the reports of nearly all workers came late at 15:19 to 15:21; that this was the reason is likely, not proven. Late reports can make the repair program restart healthy syncs (see 5a).
- **What to do:** build it once a night, or when somebody joins, with low priority, and restart the relay once. It is code in the sync's folder, so it needs your yes; the sync itself is not restarted.
- **What you would notice:** a new Mac joining by day starts from last night's archive and catches up on the rest. If that archive is older than two days, the setup says so and names the command to build a fresh one on the group server (`bootstrap-archive`). Without about 65 GB free there is no archive at night either; tonight we clear old test copies until 90 GB are free.
- **Ready since 16:15:** two changes, 46 of 46 tests green together; the setup script for Windows is changed too, but could not be run here.

**Answer:** "yes, archive at night".

### 3. The new sync program, and after it the new healer

- **A fresh case (30 December, 17:23, g1-m07):** five new files of the Trinity editor stayed behind while the changed ones went out, so that plugin could not be built anywhere. By the Mac's own log every round has taken 15 to 25 s longer since the first new file was written, for sending and receiving. The likely reason, from the code: for each new file the installed program asks git for the whole history and gives up after 10 s, again in every round. We bring such files over by hand from the hub; the new program does not have this fault. **Measured since (18:00 to 18:25): git cannot be made fast enough.** The question needs 15 to 17 s of pure computing time on the hub in every form that ran to its end, the limit is 10 s, and it grows with every commit. The new program does not ask it any more; it asks only for the files concerned.

There are two separate programs, so two separate decisions:

| | Cures | Measured |
|---|---|---|
| First yes: the new **sync program**, on one machine | Slow rounds, and it protects that machine's unsent edits better | g1-m18 up to 350 s a round, g1-m15 about 100 s |
| Second yes: the new **healer**, for all | Machines being reset although they are healthy | five known cases since 25 December, among them energy and BIM on g1-m15; none since 29 December, 22:30 |

**The false resets end only with the second yes.** Until then the danger remains.

- **Why the rounds are slow:** most likely because the sync asks git about held new files again in every round. After we shared the held files of g1-m15 and g1-m18, and the machines had taken them in, their rounds fell to between 1 and 6 seconds. g1-m07 is slow for another reason we do not know yet.
- **Its memory:** the installed program takes 2.2 to 4.5 GB on every 16 GB Mac, because it keeps its whole history in memory twice, more than half of it old deletions. The present draft does not cure that and may need about 0.4 GB more; the changes that bring it down are described, not written (`sync-memory-2026-12-30.md`).
- **Two more reasons, found on 30 December:** the installed program holds back new files when git's search of the whole history takes more than 10 seconds, so other machines get changes without the files they name (g1-m18 sent edits in 214 ten-minute spans of two days, new files in 14). The version on live asks only for the files concerned. And the installed program is probably the largest source of requests to the hub's store, up to about 6,600 of 11,500 a second (calculated from its source); that repair is described, not written.
- **What to do:** you start the sync program on one machine with one command, and it runs there for some hours. Before the second yes every machine has to be copied completely. **As of 30 December, 06:24: no machine is copied completely in the strict sense.** The full looks at g1-m01, g1-m02 and g1-m11 are done and stand as far as we have checked, but they leave out files over 1 MB, ticket folders, folders unchanged for 14 days and edits that kept a file's size and are older than 72 hours. One script for the newest edits also missed files; it is replaced and those copies are made again. Please wait with the second yes until this page gives a number of open files per machine. g1-m04, g1-m09, g1-m13 and g1-m19 are silent and cannot be copied.
- **Recommendation:** first yes, after point 1. The steps are in `one-machine-only.md` (ticket `LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE`) and in `for-the-user-healer-2026-12-30.md` (ticket `EVERY-WORKER-READY-AND-SELF-HEALING`).

### 4. May g1-m14 take our build units?

- **Why it is worth it:** in the hour from 08:08 to 09:12 it had room for a typical job in every single minute, about 5 GB. The two machines open now had it in 95 % (g1-m16) and 50 % (g1-m21) of the minutes. No other machine that we could open comes near.
- **Please look first:** three folders below its `.cache` are not saved anywhere: `live-tree` (211 MB), `native-mcp` (1,193 MB) and `fleet-view-tests` (133 MB). Do you still need them? Then please move them out of `.cache`.
- **They are at risk even if the machine stays closed:** a clean-up of ours deletes such folders when the disk gets short: below 28 GiB what was untouched for seven days (for `live-tree` from 1 January, 06:05), below 24 GiB nearly at once. It has 38.8 GiB free today.
- **Recommendation:** yes, after a look at the three folders. We would close it again by itself at 32 GiB of free disk.

### 5-0. g1-m08: a snapshot, if you want to be certain

- **What happened:** the automatic clean-up on g1-m08 deleted 40 MB from the folder that keeps overwritten edits (`.cache/f/lost`), on 30 December at 03:11. They were older than 30 days. We do not know what was in them, nor whether another copy exists. Most likely it was one old git index file, which git makes anew: its name stood in the list of 29 December and is gone now. Not proven, because its size was not recorded. The next deletion there is possible on 14 January at the earliest.
- **What we did:** since 06:31 the clean-up may no longer touch that folder; we are checking when each Mac takes the change up.
- **What only you can do:** on g1-m08, in a terminal, run `tmutil listlocalsnapshots /`. It only lists. If a line is dated before 30 December, 03:11, tell us and delete nothing there: the edits can probably be brought back from it.

### 5f. May we switch off the tool server `semio` for Claude sessions? (30 December, 10:35)

`.mcp.json` starts two servers for every Claude session: `repo` (small) and `semio` (`repo dev mcp stdio os …`, the tools for working in the running semio system). The second one is switched off on g1-server and runs everywhere else.

- **Cost:** at 10:30 one session counted 61 of its processes on 13 workers with 24.2 GB; my own count at 10:34, only from the largest programs of 12 workers, gives 16.8 GB. Both are lower bounds. This memory is what our tests and builds lack there. By the code each of these servers also holds a booking for its whole life in the budget that decides whether a test may start. If they all ended, this would come free, at most (10:37, swapped memory included): g1-m15 3.0 GB, m07 2.7, m16 2.3, m21 1.9, m18 1.3. For comparison: no open worker had room for a type check of 3,192 MB then, the best was g1-m16 with 1,174.
- **What would change:** one line in the shared `.claude/settings.json` (`"disabledMcpjsonServers": ["semio"]`). New sessions no longer start it; running sessions keep theirs until they end. To undo it, take the line out.
- **What would be lost:** Claude sessions could no longer read or operate the running semio system through these tools. Which of your sessions use them, we do not know. If only some do, the line can go into `.claude/settings.local.json` on the other Macs instead, one Mac at a time.

**Answer:** "yes, switch off semio", or name the Macs that need it.

### 5a. Please do not restart these seven Macs yet: g1-m02, m06, m08, m11, m17, m20, m22

**New, 30 December, 13:25: please treat g1-m03 the same way.** No restart, no reset, no clean-up of `.cache` there. A session worked on it on 21 December while its sync was off, and finished work of 21 to 23 December exists only there. **Proven (13:27):** of 65 files looked at, 13 lie in its tree and are missing everywhere else; they are copied to the hub. The changed parts of older files lie there, if anywhere, in what was set aside on 27 December about 02:00; up to 557 more files carry the same sign (a loose match, not proven). **State 14:02:** 5,040 of its 5,081 set-aside texts are on the hub and checked against its own record; 34 more are in the shared store. Only on g1-m03 are still: 7 files above 1 MB (two versions of the hub's Cargo.lock, build-owners, taxonomy, schema-catalog, two test fixtures; by their names mostly generated), 5 older entries we cannot read from here, and files of its normal tree that were never sent; the tree is being saved now. So it is not free yet.

*g1-m08 was added on 30 December: it holds 911 unsent versions of tool files, 116 of them in conflict with the shared ones. The numbers below are for the other six.*

- **What is wrong:** they receive changes but send none. Together they hold at least 17,600 files the other machines do not have (list of 29 December; newer ones and files over 1 MB are missing from it).
- **Why not restart:** a restart would most likely make them send again at once, and old texts could then replace newer ones. That includes a restart of the Mac for a macOS update.
- **What we do:** save copies first, then bring the work in, g1-m22 (331 files) first.
- **What we need from you later:** a yes for one restart per machine, when its work is in.

- **Updated 30 December, 13:36, now with g1-m03 and g1-m08:** the repair program cleans up on g1-m03 about once an hour, because its disk is below 24 GiB (last 13:30, nothing freed). By the source it takes nothing there that is not saved elsewhere, but only a pause rules it out. While it is paused, nobody repairs these Macs by themselves either, and their disks are not cleaned from outside. For all eight: `healer-pause.py apply 6 g1-m02 g1-m03 g1-m06 g1-m08 g1-m11 g1-m17 g1-m20 g1-m22 --write`. **Answer: "yes, pause".** **It has happened now (30 December, 17:16):** the repair program on g1-m16 restarted the working sync of g1-m06, only because its reports had been stuck since 16:54. Its last finished round was seven seconds before. It ended well: the sync runs again since 17:24 and only receives, nothing old was sent, its set-aside work is whole; the Mac was without sync for about 8 minutes. The careful rule we have ready would have prevented it. The same can hit the other seven at any time. **It nearly mattered earlier today too:** from 15:07 to 15:21 the reports of g1-m06 did not reach the store, although its sync worked; at 15:27 the repair program could have restarted it. The same can happen to several Macs at once when the hub is busy. A more careful rule is written and tested (31 of 31), but not live: `late-reports-are-no-standstill-stage`. The program then restarts nothing for missing reports while the Mac itself answers that its sync works. It changes the repair program, so it needs your yes: "yes, careful healer". The cause on g1-m06: one small write to the hub hung for 14 minutes and the other reports waited behind it; why it hung is not known. It came back from 15:33 to about 15:41.
- **Now, a yes or no:** may we keep the repair program away from these six for 6 hours? It may restart or reset a machine that is silent for 20 minutes; g1-m06 was silent for about 8 minutes at 06:13. The command is `healer-pause.py apply 6 g1-m02 g1-m06 g1-m11 g1-m17 g1-m20 g1-m22 --write` (ticket `EVERY-WORKER-READY-AND-SELF-HEALING`). It ends by itself.
- **Lasting, a second yes:** a new version of the repair program that leaves machines alone that only receive (`healer-looks-again-stage`). Its tests are green; its type check has not run yet.

### 5c. Nine large files: please copy them by hand

We cannot fetch files over 1 MB from the Macs. Nine that look like your own work (28 MB) and twelve that only you can judge are listed in `for-the-user-large-files-2026-12-30.md` (ticket `EVERY-WORKER-READY-AND-SELF-HEALING`).

### 5d. g1-m22: 33 files where you decide which version stays

The page `for-the-user-m22-2026-12-30.md` (ticket `LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE`) lists 89 files with two versions. For 56 we go by our recommendation unless you object; 33 need your look. All versions are saved, so there is no hurry.

### 5b. By 4 January, 22:00: keep the shared store's clean-up on hold?

- **What is wrong:** when old text replaces newer text, the newer one is kept twice: in the folder `lost` of that machine and in the shared store. Our repair program may empty `lost` on a machine short of disk once the text was published, but it does not check that the store still has it.
- **Why nothing is lost today:** the store removes nothing until 4 January 2027, 22:00. A coordinating session set that hold on 28 December.
- **After that:** the store cleans up by itself, and the last copy of such a text could go.
- **New (30 December, 11:41): the repaired check is built and tested,** but it needs your yes: it changes a file of the sync and one that is built into the native program, so it may restart the sync on all Macs. That should wait until the work of the seven Macs in 5a is saved. Even with it, a text could go if the store cleaned up later; only the hold rules that out.
- **What your yes to the repaired check would cover (three safeguards, updated 14:40):** the clean-up of set-aside files keeps a file until the store really has its content, (1) when it runs by itself and (2) when a machine tidies up, and (3) it only believes a publication that other machines can see. The third is being built; the first two are tested. Answer: "yes, three safeguards", separate from the hold.
- **Recommendation:** extend the hold by a week in any case. It costs disk on the hub, because the store keeps growing meanwhile.
- **Until then:** nobody creates or deletes anything inside `/Users/Shared/semio-store/v1/compaction.lock`; that alone would end the hold two hours later.

- **What is not shown about the three safeguards (30 December, 17:45):** one test file, for the emergency clean-up, has not been run on the new text: our safety list allows it only on the current live version, because a fault in it could touch the real sync service, and a run there would say nothing about the change. Another large test shows five failures about old build images; we are checking whether the current version fails the same way, and nothing lands before that is clear.

### 5e. URGENT: g1-m20 has only 2 to 3 GiB of disk left (30 December, 09:40)

**Update 11:10: you can free space there now.** The installation of our dependencies that had taken the disk down (5.75 GiB free at 10:12, 2.57 at 10:16) got through at 10:40; 7.89 GiB are free. About 10 GiB more would be a safe reserve. The repair that keeps such an installation from filling a disk is being built.

It is one of the seven Macs with unsent work. When its disk is full, its sync can stall or start anew. Please do not restart the Mac and leave the folder `semio` alone. Our own clean-ups find nothing there. What only you can judge:

| Where on g1-m20 | About | Question |
|---|---|---|
| `~/.cache` beside `~/.cache/semio` (a part is `~/.cache/semio-wfc`) | 65 GiB | What of it do you still need? One old folder there would end the danger |
| `/private/tmp/wfc-build-cs.sparseimage` and `/private/tmp/wfc-build-cs-host-capacity` | 13 GiB | May they go? Only if no wfc build uses them now |
| `~/.mit-bestand` | 7 GiB | Is it yours, and still needed? |

### 5g. g1-m16: short of disk again and again (updated 30 December, 11:22; no longer urgent)

12.96 GiB are free again (11:18). It had fallen from 12.8 (10:38) to 3.7. **Correction:** I wrote that nothing of ours was running there. Our own stage `dependencies` ran from 10:48 to 11:18, and up to 4.3 GiB of the fall may be its work. The first part (12.8 to 8.0 before 10:48) is unexplained, and so is what gave about 8.9 GiB back at 11:14. The folders below would still give the Mac lasting room.

- **Fastest help:** delete `/private/tmp/claude-501/s/068211072079/scratchpad/f`, if the Claude session that made it no longer needs it (a second checkout with its own build cache). `/private/tmp` held at least 27.6 GiB in all.
- **Not wholesale:** `~/.sbc`, `~/.sbct` and `~/.sbcp` (about 18 GiB) hold candidates of the CAD release, ticket GET-CAD-PLUGIN-WORKING-END-TO-END; some are named there as current. Its notes `cad-owned-disk-recovery-dec29.md` and `cad-disk-headroom-dec30-0142.md` say what is a duplicate. We ask the sessions there.
- **Please also look** which session there has been building for more than an hour, and end it if it is not needed.

### 5h. g1-m03 is nearly full: may the last old git pack go? (31 December, 01:55)

g1-m03 had 1.5 GiB free at 01:40 and 3.8 at 01:50; a build there takes 3 to 4 GiB. Our clean-ups find nothing more. One old git pack of 7.94 GiB still lies on every Mac, although all of its content is in the new one (2,729,383 objects compared, 0 missing). Removing it gives each Mac about 8 GiB, but only on all Macs at once. The shared store keeps a copy at least until 4 January.

- **Answer:** "yes, the last old git pack may go" or "no, leave it".
- **What it holds up now (03:45):** below 4.3 GiB free, that Mac takes in no more files from the others. 442 files wait for room there, and our repair of the workers' readiness waits for that Mac.
- **Until then:** please start no large build on g1-m03. Details: `for-the-user-old-git-packs-2026-12-30.md` in the ticket EVERY-WORKER-READY-AND-SELF-HEALING.

## Your work: decisions only you can take

| | Question | Recommendation |
|---|---|---|
| 5 | g1-m12: you switched its sync off. May its newer notes, scripts and source (PDF, stdio, Note) go into the shared version? On 29 December I landed 5,212 of its ticket files before I saw this: keep them or take them back? | Keep and share |
| 6 | *(30 December, 08:20: on g1-m07 the last ten old Cargo files of norm were deleted for all Macs this morning; the rest of the question stands.)* 151 old files of the norm artifacts were replaced by newer ones. May they be deleted? One of them came back from g1-m07 and would go too | Yes, once we have looked at g1-m16 and g1-m21; that is still running |
| 7 | xlsx: g1-m08 has one shared evaluation, g1-m02 has finer crates. Which one stays? | Open, please look |
| 8 | MCP: a newer version lies on g1-m14. Shall it become the shared one? 31 older files wait for this | Yes, if you finished it there |
| 9 | Energy: the mutation `configure-air-system` uses the verb `configure`, which the closed list did not allow. I added it. Keep, or rename the mutation? | Keep |
| 10 | Energy: the doors have mutations, but no model behind them. Finish or remove? | Open |
| 11 | FEM export: beams and columns are no longer exported as solids. On purpose? | Open |
| 12 | g1-m15: five tool changes of yours look unfinished (landing locks, graph in pieces, browser tools with energy export, compiler volumes, carried source). Which are done? | Tell me which |
| 13 | g1-m17: is the work on checkout amendments finished? | Tell me |
| 14 | Git objects: our rules say `.git` is never shared, but the sync sends its objects to all Macs (21 GB so far). Today 63,581 of them left the hub between 05:12 and 05:50, most likely after GitKraken staged everything; g1-m21 and g1-m06 have been behind since. They are also 45 % of all entries in the sync's journals, which slow Macs read again in every round (up to 4 minutes on g1-m03, g1-m15 and g1-m18). On 30 December at 18:12 one more file of git history, 9.9 GB, went from the hub to all Macs; without git objects in the sync it would not have. Shall the sync leave them out? It needs the new sync program | Leave them out, unless you use the history on the other Macs |

## Smaller things

- **g1-m03, 22 December:** 18 files with 502 lines (run records, memory limits on Linux, the warden) were taken back because half of the change was missing and the shared version no longer worked. They were meant to come back as one compiled set, and that has not happened. They belong to the native program, so they wait for your yes to native builds.
- **Old Docker data on the hub:** see 1b, it matters more than we thought.
- **Cisco Secure Client on the hub:** do you need it there? Every connection passes through it, and its service grows by about 1.5 GB a day.
- **A deleted ticket, was that intended?** `26/09/09/PROCEDURAL-3D-END-TO-END`, 1,947 files, about 15 MB, half of them notes. g1-m02 deleted the folder in small batches on 22 December between 00:00 and 01:40; g1-m22 still has it, and all contents are in the shared store. Our rules say that notes of tickets are kept. If it was not intended, we bring it back.
- **g1-m16, is this folder still needed?** `/private/tmp/claude-501/s/068211072079/scratchpad/f`: a second checkout with its own build cache (one image in it alone is 2.0 GiB), made by a Claude session on that Mac. `/private/tmp` holds at least 27.6 GiB there. g1-m16 had 9.44 GiB free at 10:16 and closes itself to jobs below 8. We touch nothing in it.
- **For the next native release, whenever you allow one (nothing is built now):** (three small ones of 30 December with ready texts are in `native-release-list.md`, ticket RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE) (1) a job that contains a second, measured job gets no reading of its own; the native program then charges it at least 1,024 MB the whole time (the TypeScript part, which admits our jobs on a worker, already takes off what it holds: about 430 MB of room lost on g1-m16); six such jobs since 08:08 on g1-m16, m06, m18, m15 and m07 (that all six are of this kind is inferred); (2) `repo remote-cache status`; (3) a machine that is being emptied is shown as a second worker; (4) **the largest gain:** a `repo` call that waits for memory holds about 230 MB itself, and with the native waiting for every command about 20 (measured on the hub, 12:15). g1-m17 had 87 of our small processes with 7.6 GB; how many of them only wait is published by every machine since 14:31; (5) `repo land delete --dry-run` really removes the staged file, because the native program ignores the word (the same for `repo land checkout`; only in our stage folders, never in your files). **Please do not use either dry run until then.** (6) **protects data:** before a storage image is detached by force, the native program asks who still uses it and takes a failed answer for "nobody"; it must mean "in use" (read at the source, not seen happening; the same in two files of the sync); (7) a run that waits in the queue sometimes dies of "Interrupted system call" and must simply go on waiting. (8) the list that limits our caches lost 21 of its areas with g1-m03; until they are back, these folders have no size limit (how large they are is being measured).
- **g1-m18, is the recovery guard still needed?** Since 25 December a small guard started at login (LaunchAgent `tech.semio.codex.recovery-hold`, ticket of 20 December "Restore Fleet Worker G1 M18 Readiness", still open) keeps the folders in `.cache/f/lost` from being deleted. With our wrapper it holds about 720 MB and 13 % of a core. That the process is this guard is inferred. It protects recovery data, so we leave it; if that data is no longer needed, say so.
- **Memory kept free on each worker: 15 % or 20 %?** Since 25 December, 09:03, a job may start as long as 15 % of the memory stays free (2,457 MB on 16 GB) instead of 20 % (3,276 MB). One of our sessions proposed it with its reasons on record (`result-slots-2026-12-24.md`) and it went live with a batch; we find no word of yours on it, so we ask now. The guard that pauses work when memory runs out was not changed. **We recommend to keep 15 %:** with 20 % every worker would have 819 MB less room for jobs, and most have none today. Against it: a smaller margin for your own programs. Answer: "keep 15" or "back to 20".
- **g1-m12: please do not switch its sync on before its work is saved.** On 27 December, about 02:00, g1-m03's sync was probably switched on again after a time without it, and the fleet's older texts replaced finished work there (one of these repairs we missed this morning; how much it was is being counted, inferred from times on the disk). g1-m12's sync is off now, so the same could happen there. Tell us first; we save its work and compare it.
- **The phone app of the repo dashboard and its web console wait for the native release (corrected 30 December, 16:55).** We wrote that g1-m03 held the only copy: that was wrong. The hub has had a complete copy since 23 December (`~/.local/share/semio/unpublished-edits-2026-12-23/`, folder g1-m03-dashboard), with every one of the 367 files and the one we thought missing; nothing has to be copied by hand. True is: app and console were never put live, never sent and never in git. By reading, the app cannot stand without the native part either: it needs a cache area that is compiled into Rust, and it calls 34 addresses that today's dashboard does not have. Our plan from 23 and 24 December for it is ready, and we go on from there when you allow a native release. Nothing to answer now.
- **The rule `[Dd]ebug/` in `.gitignore` keeps source files from travelling (30 December, 16:35).** It hides every folder named "debug" from the sync, also where it holds source, as in the phone app (`android/app/src/debug/`). Before the app goes live the rule needs an exception for source folders; we propose it together with the app.
- **g1-m02 too has work nobody else knows (30 December, 16:35, count not finished):** 248 whole folders with 1,658 files that are neither on live nor in any journal, among them parts of the architect plugin and play/procedural-site. We copy them first and then see what was removed on purpose. Please no reset and no clean-up of g1-m02.
- **The hub has no backup outside its own disk:** no external volume and no Time Machine destination. The saved work of the other Macs lies twice on the same disk, which helps against a mistake, not against a broken disk. An external disk with Time Machine would close that.
- **Your rule of 30 December, 17:48, holds from now on: nobody asks you to do anything at another Mac.** Requests of that kind on this page are withdrawn; where one still stands further up or down, it no longer counts. The fleet has to do it itself; what it cannot do yet is being written down and built (`fleet-heals-itself-2026-12-30.md`, ticket EVERY-WORKER-READY-AND-SELF-HEALING). g1-m03 and g1-m20 are short of disk; we look for what their own collectors may free.
- **g1-m06, late reports: the likely cause is found and removed from the hub (30 December, 17:50).** In the shared store lay 1,660 half-deleted copies of old sync code; every Mac looked through all of them over the network before it could report. 1,437 of them are moved aside on the hub (nothing deleted, the way back is one command). Whether that ends the silences is being measured.
- **`fseventsd` on g1-m16 holds 2.8 GB (30 December, 17:26).** Nothing for you to do; restarting it needs administrator rights, and how the fleet gets by without you there is part of the page above.
- **g1-m03, 47 large files and seven set-aside folders exist only there (30 December, 17:42):** 28 staffage models are the real work among them. We are looking for a way to fetch them through the fleet; nothing for you to do. Until then nobody resets or cleans g1-m03.
- **g1-m03, seven large files (small matter, no hurry):** the only set-aside texts of that Mac whose content is nowhere else; we cannot read files above 1 MB from here. By their names most are generated. If you want to be certain, copy these folders from `.cache/f/lost/` on g1-m03 to a stick or share (copy, not move): `1798099788473-f5fe13fa6d44`, `1798097281119-e67a2eb1c395`, `1798137054030-7d86f8dc71e3`, `1798329111883-f12019930825`, `1798362690495-f09744dd3ca4`, `1797752183452-8c5a11e2e982`, `1797769710202-948cdb629872`.
- **g1-m07, folder `~/.g`:** at least 23 GiB, perhaps 43, with more than 930,000 files. Nothing of ours names it. What is it, and may it go or move to another disk? g1-m07 has 13 GiB free and cannot take jobs below 20. We touch nothing in it.
- **g1-m18:** a Cargo run of about seven hours ended there at about 08:08; not by us, as far as we know. If it was yours: the Rust build cache there was removed at about 08:10, so a new start begins from nothing.
- **g1-m12:** its memory guard has not run for about 8 days, although the machine is on. Start it, or leave the machine alone as it is?
- **g1-m06:** its memory guard only watches and does not act. On purpose?
- **g1-m07:** the GIS scripts under `round-3/build/` are ignored by git, so they are not shared.
- **Two old names that nobody uses:** `🌬️air-system-design/🛠️configure/✅️native-validation/🦀️.rs` and g1-m18's `signed_length.ts`, `length-unit.ts`. May they go?
- **Soon: tests and type checks sent with `repo fleet run` go to g1-m16 only (notice, 30 December, 17:00).** Until now such jobs passed our locks and ran on any open Mac. Once the change is live, another Mac refuses them and says where they can run. Today g1-m10 and g1-m08 sent two test runs each; if those were yours, only the target changes. Compile jobs stay as they are, we only count them. If you do not want this, say "leave fleet runs alone".
- **Tests that ran on g1-m17 instead of your own machine:** from g1-m03 on 29 December 23:33 and from g1-m10 on 30 December 01:16. If their result surprised you, please run them again.
- **`repo remote-cache status` reports an invalid answer:** the cache works. Most likely only a new native `repo` cures it, and native builds are on hold by your wish.
- **Still open from before:** 8 Shelly passwords, 64 other held deletions, 32 threads for the store's server, large files on g1-m06, g1-m12 and g1-m03.
