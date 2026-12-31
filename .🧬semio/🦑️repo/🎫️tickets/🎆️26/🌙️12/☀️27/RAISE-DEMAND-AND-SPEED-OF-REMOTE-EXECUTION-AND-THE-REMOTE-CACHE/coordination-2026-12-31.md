# 🧭️ Coordination of the work fleet, 31 December 2026, from 04:25

The user's order: "Get the work fleet as productive as possible", with child sessions, each an Opus coordinator with Sonnet and Haiku workers, as fast as possible, for the long term, and without blockers.

The desktop app restarted at 04:15:28. The former chats (main session, fast-landings, change-sets, worker-readiness, lean-builds, remote-cache-exec) are not reachable any more. The coordinating session `local_be62b2a8-1838-44e3-8da8-a4a4d33bf837` takes the place of the main session: where a page says "the word of the main session", ask there.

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
3. No stage named self-check-… lands, and no cure that lets g1-m17, m11 or m20 seal their tools, until `worker-readiness` has shown that this does not restart the sync.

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
3. `pkill` and `pgrep -f` only with a pattern that cannot match your own shell, and only after looking at what it matches.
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
