# One turn of the replica on a stuck worker: walk, publish, take in, rest

27 December 2026, read-only, 14:33 to 14:45 local, by change-sets. Belongs to `publish-step-cause.md`. Sources: the machines' own reports, the last 120 log lines of eight machines (verb `log`), the source at `d9a463a0f42` (assumed equal to the installed binary) and one stored snapshot. Log times are UTC, others local. Nothing was changed on any machine.

## Answer
- **The full walk is not what holds the workers up.** It has 0 to 3 % of a turn on the stuck machines.
- **My earlier wording was wrong.** I called the 99 to 339 s a "search for own changes". The `hot` step searches nothing: it sends up to 200 recently changed files through the same publishing a second time.
- **Publishing takes 86 to 97 % of all turn time** on m03, m15, m18, m21, m22. Taking in changes gets 1 to 4 %.
- **A restart of the program relieves a machine, but the relief fades.** Seen on m11 (14:17) and m07 (14:31), which their own watchdog restarted. On m11 publishing was back at about 50 s a turn after 16 minutes.
- **`.git` is 60.9 % of the index, but not of the walk.**

## One turn, measured
The last turn in the log, seconds. The first turn of m07 after its restart is shown beside a later one.

| Step | m21 | m15 | m18 | m22 | m07, 1st after restart | m07, 3rd | m20 (healthy) |
|---|---|---|---|---|---|---|---|
| Publish | 481 | 386 | 881 | 943 | 5 | 0.2 | below 0.5 |
| Hot (publish again) | 0 | 0 | 0 | 0 | 0.2 | 0.3 | below 0.5 |
| Walk | 0.4 | 0.6 | 0.05 | 0.05 | – | 0.05 | below 0.5 |
| Take in | 2.4 | 10 | 3 | 4 | 43 | 23 | 5.9 |
| Saving state, reports, rest | about 7 | about 10 | about 10 | about 9 | about 18 | about 1 | below 0.5 |
| **Whole turn** | **491** | **407** | **894** | **956** | **66** | **24** | **6** |

There is no pause between turns that would explain the standstill. Only the `hot` step rests, by its 8 % rule, 19 to 65 minutes after a long pass.

Share of the time covered by the log (slow turns only; m20 and m16 also have fast ones that are not logged):

| Machine | Publish | Hot | Walk | Take in |
|---|---|---|---|---|
| m03 | 97 % | below 1 % | below 1 % | 1 % |
| m22 | 95 % | 2 % | below 1 % | 2 % |
| m18 | 92 % | 4 % | below 1 % | 1 % |
| m21 | 89 % | 4 % | 3 % | 1 % |
| m15 | 86 % | 6 % | 1 % | 4 % |
| m16 | below 3 % | below 3 % | 15 % | 61 % |
| m20 | below 2 % | below 2 % | 2 % | 80 % |

## The questions
**What does the walk go through?** The whole tree. It lists every directory, reads the size and time of every file, and adds every path the replica already holds: 525,000 to 547,000 paths. It enters `.git` except for private files. Then it hands the paths to publishing, 2,000 a turn; an unchanged file costs one `stat`. Beside it there are the system's file events, a sweep of changed directories, a sweep of known files and a look into recently used directories.

**Why a full walk?** By design, not as a fallback: a new one starts after 60 s or nine times the cost of the last one, whichever is longer. Lost events, more than 5,000 events at once or a changed `.gitignore` start it early. The event source is `live` on every machine whose report I read, and I found no line about lost events in the eight logs. They are short, so this covers minutes to hours, not the day.

**How long does it take?** Work per walk: m20 51 s, m16 118 s, other healthy machines 32 to 64 s, m15 39 s, m18 43 s, m21 35 s, m22 186 s. The work is spread over turns, so long turns stretch it:

| Machine | Paths a minute | Whole walk at that pace |
|---|---|---|
| m20 | 127,000 | about 4 minutes |
| m16 | 50,000 | about 11 minutes |
| m15 | 400 | about 23 hours |
| m21 | 270 | about 33 hours |

On a stuck machine the walk therefore practically never ends.

**Why does `hot` take 99 to 339 s?** It takes up to 200 paths that changed in the last ten minutes and publishes them again. For a file that cannot be published this repeats the whole chain. 99 to 119 s for 200 paths is 0.5 to 0.6 s each, close to the 0.8 s per file in `publish-step-cause.md`. That fits the same cause; it is not proven per file.

**Is `.git` the large part?**

| Part of the index | Entries present | Share |
|---|---|---|
| `.git/objects`, loose | 795,640 | 60.9 % |
| Tickets | 245,434 | 18.8 % |
| Everything else | 265,113 | 20.3 % |
| `.git`, other and packs | 267 | below 0.1 % |

Counted in the largest recent snapshot, 27 December 03:44: 1,306,454 present entries, 359 MB. The often quoted 66 % is not what I find there.
- **Not in the walk:** machines hold about 424,000 to 439,000 files, far fewer than the index has. The hub has 11,114 loose objects. How many of the walked paths on a worker lie in `.git` I could not count.
- **Where it can cost:** memory, saving the state (4 to 8 s a turn) and the start (m07: 4 minutes and 18 s from the start line to the running daemon). How much of that is due to `.git` is not measured.
- **In publishing:** the history query runs over a repository with 3.05 million packed objects, 9.4 GB. That it runs into its 10 s limit on the workers is read from code, not measured.

## The natural experiment on m07 and m11
- 13:10 UTC: turn of 144 s, publish 131 s. Then the publish step made no progress for 1,200 s and the program ended itself at 13:31:06 to be started again.
- 13:35:29: running again. Publish 5 s, then 0.4 s and 0.2 s. Take in 43, 38 and 23 s; one turn applied 421 changes, more than the 403 of the 49 minutes before the standstill (12:21 to 13:10).
- **Reason, from code:** the list of files to publish is kept only in memory. After the restart it is empty.
- **m11, the same event earlier:** no progress in publish for 1,200 s, ended at 13:17:05, running again at 13:19:26. By 13:31 publish took under 1 s and take-in 62 to 127 s. From 13:35 publish is back at 49 to 58 s a turn, take-in 71 to 105 s. Still far better than its 890 s before, but rising.
- **So it is relief, not a repair.** The program finds the unpublished files again, through the walk or the look into recent directories. How far it climbs is not known yet.
- m18 (894 s) and m22 (956 s) are close to the same 1,200 s limit and may restart by themselves. That is a guess: the limit counts time without progress, not the length of a turn.

## What helps without a new binary
| Step | Effect | Who decides |
|---|---|---|
| Save the never-published files of the stuck machines and publish the wanted ones from the hub | removes the cause for these files | main session; copy first |
| Restart the program on a stuck machine | take-in runs again; on m11 publishing began to grow again after about 16 minutes; the files stay on disk | the user: we may not restart daemons |
| Put pure scratch files into `.gitignore`, which is read while running | shortens the list | main session; those files are then never shared, and the change starts a full walk everywhere |
| Leave out `.git` or the walk | would not help the standstill | – |

Pace, slices and limits are compiled in and cannot be set from outside (see `publish-step-cause.md`).

**For the new binary:** remember files that failed the history check and wait before trying again; do not send them through `hot`; take in changes before publishing, or limit publishing by time.

## Not checked
- Which files fill the lists on m03, m15, m21 and m22.
- How long the relief lasts on m07 and m11: their `publish` times show it.

## Why the reading position of the hub stands still although the loop runs (15:45)

Question of worker-readiness, 15:41. Read in the source at `d9a463a0f42`; the live source has the same rule. Compared with the machines' own reports.

**The hub is read last, and one round over all origins can take as many turns as there are origins.**
1. A background thread reads the news of every origin at once. The result waits.
2. Per turn the program works through this result in the order of the names, `g1-m01` to `g1-m22`, then `g1-server`. It always does at least one origin and stops as soon as 0.5 s are over. The rest waits for the next turn.
3. Only when all are done is the next result asked for. An origin's position moves only when it is its turn.
4. So with long turns the hub comes up after hours. With turns of 10 to 30 s it still takes minutes, and what arrives is as old as the start of the round.

**It fits what the machines report:**
- m21, 13:50 to 15:42: the positions of m07, m10, m11 and m14 moved. Those of m15, m16, m18 and the hub did not, although all of them had published. They come later in the order.
- m07 and m18 stood still for eight minutes while they finished several turns.
- After a restart the list of files to publish is empty and turns are short, so the round gets through. m18 read everything within ten minutes.

**Recorded from 15:45 to 16:35 (reports of four machines, every 15 s): no move against the order of the names.**

| Machine | Order in which the positions moved | The hub's turn |
|---|---|---|
| m18 | m07, m10 / m11, m16, m21 / m22, hub | 15:50 |
| m18 | m07 / m10 / m11 / m15, m16, m21, m22, hub | 16:14 |
| m18 | m07 / m10, m15, m16, m18, m21, m22, hub | 16:26 |
| m07 | m07, m10 / m11 / m16, m21 / m22, hub | 16:06 |
| m07 | m07 / m10 / m11, not finished | open at 16:35 |
| m21 | m15 / m16 / m18, m21, m22, hub | 16:13, the first time since 13:50 |
| m22 | m03, one move in 50 minutes | not reached |

A slash separates two reports. The order was predicted before the recording. The hub was read every 12 to 24 minutes on m18, once in 50 minutes on m07 and m21, never on m22.
The change for this is written as `hub-first-stage` (on top of `held-base-stage`), not compiled at 16:35.

**Why changed files arrive and new ones do not:** there is no second way for a file. There are two sources. A worker's change stands in that worker's own journal, which is read before the hub's. New files do not leave the workers, so the hub publishes them. Of the 820 rows without a base in the hub's journal since 12:30, none has a twin in a machine's journal. They come only with the hub, that is last. So a machine gets the importer first and the imported file up to hours later. **That is the pattern behind most broken halves of today.**
Not explained: m07 lacks new files from before its position. Those are read but not applied; their contents may still be missing.

**`queue.incoming` 0 does not mean up to date.** It counts what has been read. Compare the position with the size of the hub's journal.

**For the new binary, in order of effect:**
1. Read the hub first, or start each turn with the origin that has waited longest.
2. Give the reading more than 0.5 s when the turn before was long.
3. Together with "take in before publishing" and "let failed files wait" from above.

Without a new binary only short turns help: fewer files in the list to publish, or a restart by the program's own watchdog.
