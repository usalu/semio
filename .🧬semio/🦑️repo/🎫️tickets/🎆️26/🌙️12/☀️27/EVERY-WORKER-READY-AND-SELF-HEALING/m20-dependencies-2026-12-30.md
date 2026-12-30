# g1-m20: our own stage `dependencies` fills the disk

30 December, 10:40, local times. Read from published records and live's source. Nothing was changed on g1-m20.

1. **It starts again by itself.** Condition on live: 2,338 MB free (the floor of the disk guard). First pause 30 s, longer after each further failure, at most 20 min. It started again at 10:21:52 with 4.24 GiB free.
2. **Why the check before the start did not help:** `readyDiskNeedV1` counts only runs that ended by themselves. The run stopped at 10:15 had written 3,747 MB and is left out; the older ones say 0 to 92 MB, so it asks for 1,024.
3. **Leftovers:** a half-built generation in the dependency image. With unchanged inputs the next run continues it, otherwise our own code removes it (`discardUnreadyJavascriptDependencyGenerationV1`, exact folder below the store). Its size cannot be read from here: the mesh does not list `.cache`. After the stop, free space rose from 2.51 GiB (10:17) to 4.36 (10:20) without a step of ours; 0.2 of it was the Bun cache. No deletion by hand is needed.
4. **The run of 10:21:52** was clearing old generations at 10:35, with 5,757 MB free. Lowest value seen: 4.00 GiB.

5. **It is through:** the run begun at 10:35:57 ended well at 10:40, 6.56 GiB free.

## What asked for it

- `bun.lock` and `package.json`, sent once today by g1-m03 at 09:56:41: one new package, `luxon` 3.7.2. All other sendings of manifests today by the hub carry the same contents as before.
- The stage's digest was `0762f9` on all machines until then, and is `f111e0` on m14, m20 and m22, which have run it since.
- Recorded runs today: 20 on 11 machines, 8 of them not finished, 201 minutes in all; six more were still running at 10:41. All belong to two digests. So it does not start at every change, but one added package makes every worker run it, and a run that is ended begins again.

## How much disk a run takes (`disk-during-stage.py`, samples of one minute, every writer of the machine counts)

| Machine | Run | Before | Lowest | Fall |
|---|---|---|---|---|
| m14 | complete, new digest | 37.38 | 37.32 | 0.06 GiB |
| m22 | complete, new digest | 31.03 | 30.73 | 0.30 |
| m20 | cancelled at 10:15 | 6.00 | 2.57 | 3.43 |
| m20 | from 7.43 at 10:26 (lean-builds) | 7.43 | 4.00 | 3.4 |
| m07 | since 10:01, still running | 19.82 | 15.07 | 4.75 |
| m02 | since 10:00, still running | 13.07 | 7.78 | 5.29 |
| m17 | 07:29, ended | 26.87 | 22.12 | 4.75 |

The growth in the records (0 and 167 MB) is the difference between start and end; the fall in between is larger. The largest seen is 5.3 GiB; with the floor of 2.3 that is 7.6. **Eight GiB free at the start are enough by what was seen; the partition wants 12.**

**State at 11:00.** Complete on the new lock: m14, m22, m20 (10:40), m07 (10:52), and m06 (10:59, with a digest of its own, `1788ac`: root and top-level manifests and locks have live's sizes, so the difference is probably in a manifest further down). Open: m02, m11, m15, m17, m18. m18 fell by 3.45 GiB so far.

A run that is handed over when the readiness role restarts leaves no record. m07 went from 19.82 GiB (10:01) to 14.77 (10:52) over two runs, while its record names only the second one with a fall of 0.16. So the recorded growth is too small as a measure; the fall from the samples is the better one. Journals of the main session: the root lock was sent about one to three times a day in the last days.

**State at 11:18.** m02 (11:04) and m16 (11:18) are complete as well. m16's run began at 10:48:33: the start record of 11:04:22, which I first took for the start, was written anew when the readiness role restarted. The start records of the other machines can be too late in the same way.

**g1-m07 and PointPlot:** neither its own text nor half received. The message is of 29 December, 00:39, from the stage `workspace`, which has waited behind the held `native` since and so still shows it. m07's root `bun.lock` and `package.json` arrived at 09:56 with live's sizes, and its run of 10:47 ended well with the same digest as m14, m20 and m22.

## Holding only this stage on one machine

There is no supported way. `✋️holds/🔣️holds.json` holds whole stages for all machines, and `dependencies` is not one that can be held. The mesh has no verb for a stage: `stopped` and `service` act on the whole service, `restart-ready` starts it anew. The line of the partition ("below its reserve, the command starts all the same") belongs to our general clean-up before any command. It is a request to free space, not an admission.

## Repair: `disk-stop-teaches-the-need-stage` (6 files, 1 changed, 5 new)

- After a stop by the supervisor, the stage starts again only when twice what it had written is free, and at least that plus the floor. A success forgets this. The ceilings of the policy stay.
- **Refresh of a ready machine:** short of space means put off, before any repair or clean-up of this stage. The machine stays `ready` and says path, needed and free MB in English and German; it looks again every minute. A machine that is not ready keeps today's way, clean-up included.
- Tests: red on live 5 of 6, green 6 of 6; vectors, a Python model and Ajv agree. Neighbouring readiness tests: 60 pass, 1 runs into its limit of 5 s in the group; alone it passes on live and with the repair.
- `stage-reach.py`: clean. Types not checked. Not tried on a worker.

**What landing restarts on the seven**
- Readiness role: yes, after two quiet minutes. It takes over a running stage. For some minutes after that a machine can say it is not ready, until its first probes are through (m02 today from 10:39).
- Agent: it holds this file too by its kind, and restarts at a quiet moment. Not checked file by file.
- Sync: `🚦️ready/🟦️.ts` is in the sync's code digest (1 of 4,169 files). By the journals this same file changed 1 to 4 times on each of the seven since their sync started (24 to 29 December), and 147 to 558 files of the digest did; none restarted. So a restart is not expected.

**Limits**
- A stop for another reason than the disk is also recorded as `cancel`. Then the stage waits for more space than it may need.
- The general clean-up below the partition's reserve of 12 GiB, every 30 minutes, is another rule and stays.
- The first run after a lock change has no lesson yet: it still starts at 2.3 GiB free and may be stopped once. Asking for the fall seen on other machines would cure that; not built.
- After seven days without a success a machine stops being ready.
