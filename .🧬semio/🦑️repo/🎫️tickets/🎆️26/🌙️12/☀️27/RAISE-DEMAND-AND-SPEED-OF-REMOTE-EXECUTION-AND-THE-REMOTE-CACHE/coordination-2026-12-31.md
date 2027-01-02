# 🧭️ Coordination of the work fleet, 31 December 2026, from 04:25

The user's order: "Get the work fleet as productive as possible", with child sessions, each an Opus coordinator with Sonnet and Haiku workers, as fast as possible, for the long term, and without blockers.

The desktop app restarted at 04:15:28. The former chats (main session, fast-landings, change-sets, worker-readiness, lean-builds, remote-cache-exec) are not reachable any more. The coordinating session `local_be62b2a8-1838-44e3-8da8-a4a4d33bf837` takes the place of the main session: where a page says "the word of the main session", ask there.

## JOBS ENDED BY MISTAKE at 17:27:44 (lean-builds)

- `pkill -f '<name>' -n` was typed by lean-builds. **On macOS an option behind the pattern is a second pattern:** it matched every process of this account with "-n" in its command line. Six background jobs of four other sessions ended with exit code 144 (`bnx0mee49`, `bqzyx3ijl`, `brkg3wh2z`, `by7ocgvax`, `b43gsgpck`, `bnqefwwu0`), and the relay service, which came back at 17:28:13. Whoever misses a job starts it again.
- **Do not use `pkill`.** Print number, start time and command first, then end exactly that number in a second command (rule of 13:50).

## Streams

| Name | Aim | Ticket folder (all below `🎆️26/🌙️12/☀️27`) |
|---|---|---|
| `remote-exec` | real jobs on every worker that may take them, high cache hit rate | `RAISE-DEMAND-AND-SPEED-OF-REMOTE-EXECUTION-AND-THE-REMOTE-CACHE` |
| `worker-readiness` | every worker ready, with disk and memory, healing itself | `EVERY-WORKER-READY-AND-SELF-HEALING` |
| `fast-landings` | finished stages reach live quickly and safely | `FAST-LANDINGS-AND-TESTS` |
| `change-sets` | changes that belong together leave together, after they compile | `LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE` |
| `lean-builds` | every build step fits 8 to 10 cores, 16 GB memory, 256 GB disk | `FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS` |
| `live-is-whole` | live compiles; open blockers in the code are mended | own ticket, to be opened |
| `play-on-the-fleet` | semio-tech play built only on idle workers, as the real test of all streams; its gaps go first in every stream | own ticket, to be opened |

## Session ids, for messages

| Name | Id |
|---|---|
| coordinating session | `local_be62b2a8-1838-44e3-8da8-a4a4d33bf837` |
| `remote-exec` | `local_22bfffec-5270-44f1-93fb-bad2dab2347f` |
| `worker-readiness` | `local_225a9301-00e7-477c-ac18-f6af1d8e2562` |
| `fast-landings` | `local_ec605557-770e-41ca-a46e-e0dd92b9a548` |
| `change-sets` | `local_49a9470c-3a24-4d1d-b540-2cb2a7ba7803` |
| `lean-builds` | `local_3e9bdbc2-0183-4563-893e-29d40f1a1c95` |
| `live-is-whole` | `local_f999e6dd-4884-4ca4-9729-d7eb49ed0722` |
| `play-on-the-fleet` | `local_87956580-4303-430d-b60a-ca3e3198c353` |

## State at 04:22 (measured, `repo fleet status`)

- 15 workers are registered for remote execution; only g1-m21 is open and idle, 14 refuse (marks, disk or memory).
- **Corrected 04:46:** the first figures here (39,748 compiled, 17,743 restored, 163,318 found, 220,484 not found) covered only g1-m01 to m07; the reader is cut off after 0.4 s and prints a partial sum without saying so. Whole fleet, cache answers from 30 December, 04:00 to 31 December, 04:00 (measured by `remote-exec`): **552,954 found, 943,829 not found**. About 325,000 of the misses are the hub's own question to 22 machines every 5 s (rate measured, cause inferred), not lost results. The same 24 h, whole fleet without g1-m09 and g1-m19 (measured by `remote-exec`): **105,694 units compiled, 33,141 restored from the shared cache, 61,582 from the machines' own stores, 6,767 sent to another machine** (282 an hour), 1,773 of those compiled at home after all. The cache was full until about 09:00, so the day is worse than usual.
- g1-m03 has 1.4 to 3.8 GiB of free disk; g1-m02, m06, m07, m15, m16, m18, m20 are below 24 GiB.
- Stage `native` is held on g1-m08; g1-m22, m07 and m16 show a fault in their readiness record.

## State at 06:19 (replaces what stands below where they differ)

- **No machine takes units of others at the moment.** g1-m18 and g1-m10 were open for a while and are closed again, until `a-worker-without-its-sandbox-takes-no-units` (step 1 of 3 live since 06:17:18) and `lent-work-runs-behind-the-machines-own` are live and proven. g1-m21 refuses everything since 05:25:58 (32 attached disk images; `images-of-gone-lanes-are-let-go` repairs it).
- Compiles of ours run one after the other on g1-m17; `remote-exec` gives the turns.
- Live since 04:42: see the landings in FAST-LANDINGS-AND-TESTS/orders and LIVE-IS-WHOLE. 130 lock files fit again since 06:17. glTF compiles without its editor since 05:54:36.
- The self-started graph read is ended since 06:18; it may begin again until `a-whole-graph-is-read-on-request` is live.
- `📋️build-owners.json` names no missing folder any more since 06:17:54; plans of single projects should come within minutes.
- Light runs go only through `light-keeper.py` (it shares copies).

## DANGER, since 14:33: no restart of the sync on g1-m06, m11, m17, m20 (and m02, m08, m12, m22)

They hold about 6,300 unsent files (more on m02, m08, m22). A sync that starts anew there may send all of it to every Mac by itself, as g1-m01 did today. So, until the main session takes this line away:
1. No restart, reset, reboot, switching on or new program on these machines, by nobody.
2. No native `repo` is installed or published anywhere: one Mac with a new one spreads it to all after 30 minutes. Compiling and testing on a worker is fine.
   Rust SOURCE of `repo`, the sync and the dashboard crate stays off live: whether a Mac builds a new program from it by itself can only be seen at that Mac (no sign that one does). All other Rust source lands as usual. `sealed-programs.py` (ticket of `change-sets`) must give exit 0 before anything below `🧰️framework` lands.
3. No stage named self-check-… lands. The cures that let g1-m17, m11 and m20 seal their tools MAY land: `worker-readiness` measured at 14:47:53 that all four sealed today and kept the same sync process.
4. `.cache/f/lost` on the Macs, above all on g1-m11, is cleared by nobody and no program of ours: 12 texts of a person that were set aside this morning exist only there (ten Cargo.lock files, two Rust files of the WFC fill tool).

## OUR LOAD ON THE HUB HAS A CEILING, since 21:50 (replaces "QUIET ON LIVE", ended 21:45; block live 21:22:07)

Measured tonight: the uploads of g1-m15, m18 and m21 take 65 to 83 s a round when the hub is quiet and 136 to 153 s at a load of 35. So our tests and checks slow down every Mac.
1. Nothing heavy of ours starts on the hub while its load over five minutes is above 24 (to be corrected by the experiment of 1 January). Two test turns side by side at most, one copy at a time.
2. What can run on a worker inside the fence (live since 21:22) goes there.
3. The sync applies source files NEWEST FIRST, `.lock` and tickets too, plan by plan. A long queue says nothing about order. Step 2 lands only when EVERY Mac has step 1.
4. A manifest of somebody else is called wrong only after a trial against ALL workspaces that may own the crate (root, framework, hub).

## THE USER'S ORDER OF IMPORTANCE, since 18:15

The user: "The workers started working, keep on getting remote execution, remote cache ready, there wont be much headroom on the workers to build semio-tech play. The play website has low priority. Important are the mechanisms, so that when the workers idle again, it works blazlingly fast."

1. The Macs' own people. Their request waits longer than 120 s: our work on that Mac ends, builds and proofs included.
2. What gives them memory and speed: the memory cure, then remote execution and the shared cache.
3. Proofs of those mechanisms, then the checks for the smaller sync.
4. `play`, last, only on a Mac that is idle. No Mac is reserved for it any more, g1-m21 included.

## THE HUB'S RELAY IS PAUSED, since 19:26:05 (coordinating session)

`tech.semio.fleet.relay` serves the groups g2 to g5; none is mounted. Since 17:35 it packed the whole tree (1,388,328 files, 17.3 GB) about once an hour and tried its kit in vain ("code-changed-while-copying"). Paused with `launchctl bootout`; its settings file and its last archive (18:57) stay. Way back, only by the coordinating session: `launchctl bootstrap gui/501 ~/Library/LaunchAgents/tech.semio.fleet.relay.plist`. To be mended before that: no archive while no group is connected, and none again when nothing asked for it. A restart of the hub or a new sign-in loads it again by itself.

## DANGER, ADDED 22:50: g1-m11's sync is OFF and stays off

At 22:37:08 its sync was started anew (the old process ended by an interrupt, exit 130; who did it is not known), found its seal and sent 14 files from 22:38:56 to 22:39:01; then somebody switched it off ("deliberate"). About 2,150 unsent files wait there, some of 26 December.
1. Nobody switches it on. No restart, no healer.
2. The 14 go back on live to the texts before 22:38:56, since they call names only g1-m11 has. BEFORE the sync there is ever switched on again, the author's 14 texts must be protected on that Mac: live's older ones would replace them. Paths and sums lie beside the secured texts (`own-texts-secured/g1-m11`).
4. While it is off, g1-m11 misses every landing from 22:39 on, the gate's steps 3 and 4 among them. The sync takes the newest first, so after switching on step 4 would come before step 3: look at that first.
3. The same can happen on g1-m02, m06, m08, m12, m17, m20 and m22: a guard of `worker-readiness` may run `sync-off` there, once, when it sees a restarted sync. Never `sync-on`.

## DANGER, ADDED 19:35: g1-m03

Twelve large files of the plant catalogue (`🧍️staffage/🗂️catalog/🌳️vegetation/`: crab-apple, sweetgum, rhododendron, rosemary-bush) lie only on g1-m03 and are not secured. Until somebody has copied that folder: no restart, reset, rebaseline, sweep or clean-up of any kind on g1-m03, by nobody and by no healer.

## MESH CALLS: ONE FOR MANY FILES, since 18:06

`repo fleet mesh call` costs about 45 s and 3.2 s of CPU at its start, the call itself under 1 s; at 17:53 there were 23 of ours at once, a good part of the hub's load of 80. Until `a-mesh-call-starts-at-the-door` is live: `read` takes a LIST of paths, so one call per machine and not one per file; at most 4 calls at once per session, workers included; no loop that asks all machines more often than every five minutes.

## TESTS ONLY BY THE KEEPER, since 15:45

Tests of stages go only through `light-keeper.py add` (ticket FAST-LANDINGS-AND-TESTS), no run started by hand past it. A run by hand takes a whole slot for one stage; the keeper puts up to 15 files into one and knows the order of importance. What must go first: one line to `fast-landings`. Landings come in batches at about :00, :20 and :40.

## CLAIM YOUR FOLDERS until 16:30

`~/.local/share/semio/*-folder` holds 30 source folders for worker runs, about 4 GB. Whoever still needs one writes its name and until when below this line. At 16:30 the main session removes the others. Whoever lays a new one removes it after its last run.

- needed:
- **remote-exec:** `nice-proof-folder` (a few KB; the priority proof of every machine sends it anew, keep it). The two glTF runs use `whole-13-gltf-folder` of live-is-whole, done by about 17:00. `play-wasm-return-folder` belongs to play and is still needed for the wasm proof. Nothing else is mine.

## STATE at 15:06

- Live: graph switch step 2 (14:48:14), all 185 locks (14:48:15 to :22), sandbox step 2 (14:56:17) and step 3 (15:05:56; g1-m03 gets both in order).
- The quiet window is over. The rules on searches stay. Hub: 46.7 GiB free.
- Next landings: lent booking (cache for carried jobs), priority stage, opening ends with its watcher, handoff (g1-m17). Then the openings: g1-m10, g1-m18.
- THE USER'S WORD at about 14:54: "Storage is only a problem because old builds, generated files, etc pollute the disk." So: whoever makes something, removes it after its last use. `worker-readiness` leads the clean-up.
- Healer pause for g1-m06, m11, m17, m20 until 1 January 02:55.

## HUB DISK IS FREE AGAIN: 35.7 GiB at 14:22

The line is open (`quiet` taken away), the store takes uploads again (above 27.8), carried jobs may go. The exception below 28 GiB is over; the old line counts: no new copy or compile below 28, stop at 25. Keep it above 28: that is what the whole fleet hangs on.

## THE USER'S WORD, 31 December, about 14:16 (goes before older lines on this page)

"You must decide everything on your own. Leave nothing for later approval by me. The work fleet must have maximum velocity."

- Nothing waits for the user any more. What was marked "the user's yes" goes to the main session (local_be62b2a8…), which decides at once: files on other machines, holds, releases of native, mesh and sync programs, hooks, clean-ups.
- Proof does not get smaller by it: tests, types, would-promote, a way back, first one machine and then the others.
- What stays: nobody's unsent work is lost or overwritten (secure it first); no sandbox, sign-in, memory guard or check is weakened; no password, key or permission window is answered for the user; `.git` is not touched; the user commits and pushes play.
- If a step really needs the user's own hand, name it to the main session in one line and go on with something else.

## RULE since 14:10: searches on the hub

At 14:07 the hub had a load of 78 and its disk 26,000 accesses a second, mostly from our own searches over the whole tree; a question to another Mac took 30 seconds.

1. No `find`, `du`, `grep -r` or `git grep` over the whole repo, `.cache` or `~/.local/share/semio`. Name the folder; for names of tracked files use `git ls-files` with a path.
2. One such search per session at a time, workers included, with `nice -n 19` and a time limit that also ends its children.
3. Before you start one, look with `ps` whether the same one of yours still runs.
4. A result that several sessions need is written to a file in the ticket and named here.

## RULES since 14:10: landings

1. A stage that raises a stamp of the graph (a version number that counts for every project record) lands only with the word of the main session, gathered with others of its kind, and after step 2 of the graph switch. It makes all 6,064 records stale on every machine.
2. An incoming text takes the place of an unsent local one and sets it aside (162 files on g1-m17, m11 and m20 since 07:23; that is why they cannot seal their tools). Before a landing, ask whether a receiving machine holds an unsent text of its own for one of the files. `fast-landings` builds the check, `change-sets` has the lists.

## RULE since 13:50, for every session and every worker of a session: ending processes

At 06:33:57 a command of ours ended the Claude app, the hub's sync and every other program on the hub that had a child process, those of the user included. It had computed its list with awk; `if(k[pp[x]])` CREATES the entry it asks for, so the list held every parent process of the machine.

1. Never pass a computed list (awk, pgrep, a script) straight to `kill`. First print it with pid, start time and command; then end exactly these numbers in a second command.
2. Stop if the list holds a number below 1000, more entries than you expected, or one process that you or your worker did not start.
3. NO `pkill` AND NO `killall` AT ALL, since 17:35. On macOS an option behind the pattern counts as a second pattern: `pkill -f name -n` ended six jobs of four sessions and a service at 17:27:44. `pgrep` only to look.
4. To end a run and everything below it, use its own cancel way, or the process group you started it in (`start_new_session`), never a tree computed by hand.
5. Pass this rule on to every worker you start, word for word.

## Restart at 13:35 (read this first)

- The app was closed from about 06:34 to 13:29:58, on a hub that did not reboot. With it ended every program of ours, also the detached ones (guards, bells, watchers, `no-self-started-graph-read`). The sync of the hub started anew at 06:34:12. Nothing of ours worked in between; all closing marks are still there (26).
- **Exception since 13:56 (main session):** light runs on a copy that already stands may go below 28 GiB, one at a time, start at 23.5, stop at 23.0, only those in the order given to `fast-landings`. No new copy, no compile, no pool. A program that refuses for lack of room is not gone round.
- **Hub disk: 23 GiB free, below our stop of 25.** The light line is paused (`light-turns/quiet`). Until 28 GiB are free: no new copy, no compile, no pool. `fast-landings` clears old copies (`copies-cleaner.py`), nothing else is deleted.
- Each stream starts its own guards again, once, after `pgrep`, detached. **"Detached" was not enough today**: what must survive the end of the app belongs into a service of the machine; say which of yours that concerns.
- Look at live before you go on: somebody may have changed files in these seven hours. Compare the bases of your stages first.
- Order as before: sandbox steps 2 and 3, priority, then the change sets, then the graph switch, lanes, the rest.

## Warnings in force

- Lifted at 05:37: sites may be promoted again (`site-receipt-is-passed-on-stage` is live; `--expected-destination-receipt` works as before 04:21). A machine that has not received the file yet still has the fault: check that its `🌐️site/📜️script.ts` contains `expectedDestinationReceipt` first.

- **Since 05:31, nobody runs `repo tools setup` (above all not `setup all`)** on the hub, g1-m02, m08, m10, m11, m14 or m17, nor starts anything that runs it, until `a-plain-store-is-no-leftover-stage` is live: when no process uses it, the command takes the plain Rust store (0.2 to 13 GiB of compiled units) for a leftover and removes it (`worker-readiness`). Shown complete only on g1-m11; the counts for g1-m17 and m08 had broken off (corrected 05:36). The readiness role does not start it by itself as long as `native` is held, so nobody lifts that hold before the repair is live.

## Who decides

- **Only the coordinating session lands on live.** Hand over: stage name, sum, files, papers, what was not run, how to roll back.
- Decisions of the USER stay the user's. Nobody goes round them, nobody infers a yes: `holds.json`; publishing, approving, sealing or installing a native binary, healer, mesh or sync program; held deletions; the last old git pack (`for-the-user-old-git-packs-2026-12-30.md`); the machines g1-m01, m04, m05, m09, m13, m14 for our jobs; Docker data on the hub; code copies that were moved. If one of these blocks you, prepare it until only the yes is missing and send one short question with the gain and the way back.
- Marks and class marks are opened only on the word of the coordinating session, one at a time, each with its evidence.

## Rules

- `CLAUDE.md` of the repo applies. No git command that changes anything, no worktree, no sudo. End only processes you started yourself.
- Never edit the live tree directly except files in your own ticket folder; code goes into a stage below `~/.local/share/semio`.
- Nothing that weakens a check, a sandbox, a sign-in or a memory guard. Other machines' `.cache` and logs are closed on purpose; do not go round that.
- Hub (`g1-server`): `hub-rules-for-everybody.md` in FAST-LANDINGS-AND-TESTS. It compiles nothing for other workers. Below 28 GiB of free disk no new copy or compile, stop at 25. One copy at a time. Stage tests only through `parallel-stage-test.sh`; commands on live only through `hub-slot.py`.
- g1-m02, m03, m06, m08, m11, m17, m20, m22 hold unsent work: no restart, reset, resync or clean-up of it. Sync on g1-m12 stays off, m19 stays retired. No units or images for g1-m03 below 12 GiB.
- g1-m17: one job at a time through `first-free.py`, source sent beforehand. g1-m21: one job of ours at a time through `one-watched-job.py`; the turns are given by `remote-exec`.
- Workers of each session: Sonnet for work with judgement, Haiku for reading and counting, at most three at once. The coordinator checks their results before passing them on.
- Keep measured, read and inferred apart. "Not run" is a result. Look at live before you say something is live.
- Something finished or blocked is reported at once to the coordinating session, in a few plain sentences; details go into a file in the ticket. Speak to another stream directly when only it is concerned.
- Before starting: look whether a process of the former chat still runs (`pgrep -fl <name>`); never start anything twice.

## Order of effect (first estimate, to be corrected by measurement)

1. Disk and marks: 14 of 15 machines refuse work. Each machine that opens safely counts more than any tuning.
2. Room is judged at the unit's real size (stage `room-is-judged-at-the-units-size`).
3. Live compiles, so that no machine builds a broken state again and again.
4. Change sets leave whole: fewer half states, fewer invalid cache keys.
5. Smaller units and links: the peaks decide how many jobs fit into 16 GB.

## Measured at the end, same questions as at the start

Jobs an hour sent out, machines open, cache answers found, units restored against compiled, median time from stage to live, broken crates, workers ready. Reading by `repo fleet status`, before-figures above.

## After a restart of the hub

- g1-m18 is open for compile units from 04:35:29 on 31 December, for 24 h (word of the coordinating session, 04:35). Its watcher and the guard of the watcher run on the hub and survive a restart of the app, but NOT a restart of the hub. After one, g1-m18 may be open without a watcher.
- Look: `pgrep -f "open-for-units.py g1-m18"`. If that prints nothing and the mark of g1-m18 is missing in `.cache/f/sidecars/build-scheduler.drain.json`, close it from the root of the checkout with this one command:

```bash
~/.local/bin/bun "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🏃️entry/🟦️.ts" drain set g1-m18 --reason="the hub started anew, no watcher; opened only on the word of the main session" --for=72h --by=remote-cache-exec --language=en
```

- To close it while the watcher runs: `pkill -TERM -f "open-for-units.py g1-m18"`; it sets the mark itself.
- Planned, behind room: an opening that ends by itself when its watcher no longer renews it.

## CLAIM YOUR FOLDERS (`~/.local/share/semio/*-folder`; unclaimed ones go at 16:30 on 31 December)

- **lean-builds:** `mutation-authority-pair-live-folder`, `mutation-authority-pair-split-folder` and `mutation-authority-tests-folder` (worker check of the mutation split, after its own tests are green; until 2 January). `actor-once-2-folder` (plugin build on a worker, until 2 January). `native-lanes-both-folder` (native lane tests on a worker, until they are green). `actor-once-folder` is removed.
- **live-is-whole:** `whole-12-renderer-folder` and `whole-12-apps-folder` (jobs on g1-m18, running since 15:42 or following), `whole-12-note-folder` (Rust test after them), `whole-12-remodel-folder` and the four `whole-12-cs-…-folder` (after them). Needed until their jobs have ended, `whole-12-apps-folder` until remote-exec has run both hub jobs on g1-m21, perhaps only on 1 January; the others at the latest 22:00; I remove each one myself as soon as it is done. No other folder is mine.

## 🛑️ 1 January 2027, 03:28, for everybody (coordinating session)

**No new start of the sync on a Mac with unsent work of its own, for any reason,** until the new program keeps own unsent lines (point 0 of its second build). Why: on g1-m22 65 own texts were replaced within four minutes of a new start (29 December, 02:29:31). So no `restart-replica`, `adopt`, `rebaseline`, `sync-on`, no reboot asked for, and nothing landed that is known to set one off.
- It restarts by itself (crash, reboot by its person): worker-readiness compares at once what was set aside in the first minutes, and secures it.
- Healers that would restart it stay paused on those Macs; worker-readiness keeps the pauses from running out.
- **Set-aside texts (`.cache/f/lost`) are nobody's to clear or move.** 372 of the first three Macs hold lines that stand nowhere else.
- **A landing never goes over a text whose state is unknown,** and an own lock with a package or dependency the new one lacks waits.
- **No whole-repository search** (`git grep`, `rg` without a folder) on the hub.

## ⚠️ 1 January 2027, 03:55, until the cure of `repo run` is live (`gate-reads-without-the-test-runner`, expected 04:30)
**Nobody lifts a hold on `native`, and nothing that changes native sources lands.** The readiness step `repo-mcp` would then run on every Mac, call `repo run`, and fail: Macs would stop being ready (lean-builds, read in the code). Not hit: `repo cargo`, `test-file`, `typecheck`, carried jobs.

## 🛑️ 1 January 2027, 06:20, for everybody: g1-m02, m08, m12, m22 (coordinating session)
**An open reset lies on these four Macs.** If their sync goes on and catches up, it replaces own unsent files (at least 2,067 on m22, 1,841 on m02, 1,458 on m08; m12 not counted). Their sync is switched OFF by the file `.cache/f/sync.json`, which outlives a restart (read; seen on m12).
- **No `sync-on`, no `rebaseline cancel`, no touching of `.cache/f/boot/rebaseline.json`** on them, by anybody.
- **No new sync program is published or sealed** before it can end a reset without replacing and without sending old files. A published one restarts the sync on every Mac.
- Healers are paused for these and 17 more Macs until 15:13 / 15:29; the coordinating session renews it before.
- They neither receive nor send: do not count them for an arrival, and bring what is urgent from them by the relief, with the author's word.
- g1-m11 stays off as well (own work not yet fully listed).
- **Why no restart either (worker-readiness, 06:18):** the switch outlives a restart, but should anybody switch the sync on, a new start can find its seal (about half of the starts do), and then the open reset runs to its end at once: own older files are replaced or taken out of their folders. For the same reason no new sync program is published in the store: it would restart these Macs.
- **No `restart-ready` either** on a Mac whose sync is off (m02, m08, m11, m12, m22): it ends the build agent, and the supervisor starts none while the sync is off (seen on m22 and m08, 06:10). m02 and m11 still have theirs. Builds there go on without it: room is still asked for, the cache is reached directly, each call somewhat slower (read, not measured).

## 🛑️ 1 January 2027, 07:05, for everybody: a Mac that only RECEIVES replaces own unsent texts WHOLE (coordinating session)
Tried by change-sets with the installed program (06:53 to 06:57), seen in earnest on g1-m17 at 06:58 (`🌎️hub/Cargo.lock`). Nothing is joined there; the own text goes to `.cache/f/lost`. Such Macs look for their seal only once, at the start of the sync.
- **Sync off on all nine:** m02, m08, m11, m12, m22 (since the night), and by word of 07:05 m03, m06, m17, m20. The rules of 06:20 hold for all nine.
- "The sync joins it" is a reason for a landing only for Macs that SEND: m01, m07, m10, m14, m15, m16, m18, m21 and the hub.
- Any sending Mac can fall into this state at its next start of the sync: so no such start by us, anywhere.
- Cure: the second build of the sync. It has the first place everywhere.

## 🔑️ 1 January 2027, 08:52, for everybody: the SOURCE of the second sync build is the switch (coordinating session)
A Mac takes a sealed sync program only when its own tree yields the name of that program. So **no file of the second build's source lands on live, in any stage, under any name, before the coordinating session writes "all Macs follow"**. `apply-stage.py` refuses stages named `second-build…`. On the first Mac the sealed copy carries the sum of the program as its name, never that of the source.

## 1 January 2027, 10:05: new files that exist twice
- Shown with real texts (change-sets, 10:02): when a file is NEW on both sides, today's sync on a SENDING Mac replaces the own unsent text whole with the arriving one. The old text lies in `.cache/f/lost`; the person sees nothing. "It joins" holds only for a file with a common earlier version.
- So a new file lands only where NO running Mac has anything of its own at the path. "Secured" does not lift this. The sentence on substitutes (09:14) is withdrawn.
- Ten renderer files with several versions: none lands before the coordinating session says so; every version is secured on the hub.
- g1-m03 stays OFF until its boot program's text (version 58, live has 57) has been read: a text with a higher number is the one exception under which `adopt-code` also takes Macs with a native program.
- Small stages by place for left-behind files (up to 8), since g1-m21 writes missing files anew (10:22 to 10:30: seven).

## 1 January 2027, 11:56: what our own files cost everybody
- A file that grows is sent WHOLE to every Mac each time. In two hours the hub sent 164 MB, 60 MB of it the blocker board's file (21 times 2.9 MB).
- All sessions: measuring files and logs go into `🗑️generated` (not sent). Board entries are gathered and written together, except for what shuts a workspace or concerns somebody's text being replaced.
- Nobody lands code that reads all journals per question. Measure the bytes read, not only the time on the hub.

## 1 January 2027, 12:08: we write too many files into the shared tree
- Counted: in the last hour 1,142 changes went to all Macs, 488 of them from the hub, 545 of all in ticket folders. Slow Macs have 300 to 1,350 files waiting.
- From now until the second sync program runs: working files (scripts in progress, lists, tables, drafts, page updates) live in `🗑️generated` or in `~/.local/share/semio/`, which is not sent. Into the ticket folder goes a page or script when it is FINISHED, each at most once an hour, gathered.
- Changing one page ten times in an hour counts as ten files for each of eighteen Macs.
- 12:15: by day (07:00 to 19:00) the hub runs only: what opens something shut, the door landing, short runs for the renderer (up to 300 ms answer time of the store). Everything else below 250 ms and short, or from 19:00. Reason: on m07, m10, m15, m21 the length of a sync round goes with the store's answer time (0.47 to 0.86), not with the Mac's own load.
- 12:32: THE JOURNALS ARE NOT COMPACTED (311 files), although fewer would shorten today's slow rounds: without them old texts sent long ago look like own unsent work, and a Mac that is behind could send them as new. Two holds: the switch in the tree and the lock in the store. THE LOCK ENDS BY ITSELF ON 4 JANUARY, 22:00: renew it before. Nobody calls `repo replica compaction --apply` or `repo replica compact`.
- 12:40: HALF ARRIVAL. Slow Macs get our files half an hour to hours apart and in any order. A changed file that statically imports a NEW one stops every `repo` command there until the new one arrives (shown by lean-builds, 12:34). So: new files land alone and first; the changed ones only when the new ones have ARRIVED on all running Macs, g1-m01 included; or the old file goes on as today while the new part is missing. What the trampoline loads live never asks statically for something new.
- 1 January, 18:08: LOOK AT THE REAL PROCESS TREE BEFORE BUILDING. "Waiting small" was built, proven and landed (switched off) for commands that go through the front door; the real calls showed that `repo cargo` and `repo capacity run` wait inside the native program with 20 to 41 MB and never reach it. So its gain is small; the switch stays off until the real holders of the 10 GB are known.
- 1 January, 18:55: A LINK INTO LIVE IS NO COPY. A trial copy held its test folder as a link, so 98 green cases had checked live's text and not the new one; the same kind of link let an unfinished test reach live for 18 seconds. In every trial the log shows which file really ran.
- 1 January, 18:55: BEFORE ADDING A FIELD: WHO READS THIS STRICTLY? Twice today a new field would have made older programs throw a whole record away (the warden's state, the sync's status). A file of its own, or the rules first.
- 1 January, 21:39: the coordinating session renewed the 21 healer pauses until 2 January 09:37 on the standing word "decide everything on your own" (31 December), no new yes of the user; told them at once. g1-m14 has none. Released at once if the user says no.

# 2 January 2027, about 01:55: THE USER'S WORD THAT CHANGES THE RULES
"I am the only person and all computers in the fleet belong to me. You should never ask me to ask/execute/etc something on another machine unless it is absolutely necessary (then you must find a way to fix this kind of problem on your own in the future). The fleet must be connected, all machines must reach each other, be able to communicate with each other, self-healing, etc. Every machine must be able do that on its own for all other machines. The fleet must keep on operating even without me."

WHAT FOLLOWS (coordinating session):
1. There are no "people at the Macs". What writes there are the user's own AI sessions. Notes on the board are for THEM. Nobody writes "its person should", nobody waits for a person, no list "for the user's talk".
2. Promises to "g1-m01's person" and the like (the plugin place) end. Two texts of one file are two sessions of one owner: read, join, compile, land. What protected people stays for the WORK: nothing unsent is replaced before it is secured, nothing is thrown away, compiled beats newer.
3. Files of any size on the fleet's Macs may be read in order to secure them.
4. Decided by us, not by the user: first Macs for the new sync, healer, pauses, marks, switches, which Mac comes back. g1-m14's mark ("unsaved folders below .cache"): first copy those folders whole to the hub, never delete them, then the Mac is free.
5. Whenever a step today needs somebody at a Mac, that is a FAULT of the fleet: note it, and build the way so that any Mac can do it for any other. Closed list of orders, no open shell, each order secures first, has a limit and a way back.
6. UNCHANGED: no password or key typed, no sign-in or macOS permission window answered or gone round, no guard, check or sandbox weakened, no administrator rights taken; nothing of the user's deleted for good (finished builds and our own copies excepted); no git command that changes repository or tree; nothing published outside the fleet; one change at a time on a first Mac, with a tried way back.
7. To the user goes only: what was done, what it brought, and what truly cannot be done without them (a password, a cable, a switched-off Mac), each with the way how it will not be needed again.
- 2 January, 02:10: the coordinating session set a healer pause for g1-m14 too (12 h, to be renewed until the new sync has stood there a day). By its own decision on the standing words "decide everything on your own" and "the fleet must keep on operating even without me"; no separate yes of the user for the pause; told to them at once. The file calls the holder "paused-by-the-user": that is only its fixed name.

## 2 January, 05:50 to 07:00: full disks were the source of the overwrites

1. Below 2 GiB plus one percent free (4.28 GiB on the workers) today's sync lays no file, but goes on sending and deleting. g1-m15 was below since 1 January 22:00, g1-m01 since about 06:00 on 2 January. Sync off on g1-m15 since 06:51:03; g1-m01 follows after its full round. Hourly securing from the switch on.
2. A deletion needs no room and arrives alone: that broke `repo` on both (the moved table of `🚧️boundary`). Rule: sets WITHOUT deletions pass a Mac that receives nothing, each named in the GO; sets with deletions wait.
3. The gate's `collect` was NOT called on g1-m15: below the hard floor it deletes unclaimed folders below `.cache` from 128 MiB, 30 minutes idle, unseen and without a copy. To be changed: named and set aside for a day first.
4. Decided by the coordinating session under the user's standing words, not asked as single questions: mesh gate 42 (live 06:52:55, reads on EVERY Mac, not only g1-m14) and the verb `sizes` (fixed list of folders, names and sizes only, first on g1-m21). A "no" of the user ends either.
5. Rule (d) `joined-again-*`: up to six files, one matter, both halves whole, on green tests, a line to the coordinator.
6. First version of the new sync for g1-m18 = 70 + guard on the Mac, trial mark, (a) small texts down to 1 GiB, (b) a deletion waits for its texts, (c) no sending over a path whose newer text waits. The rest in the second version.
7. 48,000 git files in 72 hours went to each of 21 Macs from the last commits.

## 2 January, about 12:15: the user's newest word

"Iterate as fast as you can. Dont wait for any answer by me. The work fleet must operate at maximum development speed (this  means rolling out quick and not accidentally discard work because that would slow down the development speed)"

1. Nobody waits for an answer of the user any more, in no session. The open questions of the morning (the packing tool on g1-m14, the small `repo` release for the command line, folder sizes, the read access) are decided by the coordinating session under this word.
2. Quick means: what is read, tested and has a way back goes out the same hour; several restarts of the roles become one; no "tomorrow" for what is ready today.
3. What does not become quicker: nothing unsent is replaced or deleted before it is secured; no password, no administrator right, no macOS window.
