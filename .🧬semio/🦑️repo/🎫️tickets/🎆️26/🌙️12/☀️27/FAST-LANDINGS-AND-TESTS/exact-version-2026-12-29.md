# Fourth way: workers build exactly the hub's tool version

As of 29 December, 00:55. For the decision at 09:00. "Measured" comes from journals, the store and the recorded renewals; "replayed" is a calculation on the edits of 28 December, 18:00 to 23:30; "read" comes from the code and was not tried out. Nothing of this is built.

## Recommendation

Build it, but only together with one more rule: **the hub announces a new version first and starts to use it when 90 % of the ready workers hold it, after 20 minutes at the latest.** Without that rule it makes refusals worse than today.

| Way (5.5 hours) | Renewals per worker | Minutes in which a worker refuses hub jobs |
|---|---|---|
| today | 24 to 27 | 17 to 71 |
| exact version, hub switches at once | 10 to 11 | 68 to 74 |
| exact version, hub switches at 80 % ready, at most 15 min | 10 to 11 | 5 |
| **exact version, hub switches at 90 % ready, at most 20 min** | **10** | **1** (worst worker 7) |
| exact version, hub switches when all are ready, at most 30 min | 10 | 0 |

If builds take 1.7 times as long as measured, the 90 % row becomes 9 to 10 renewals and 5 minutes (worst worker 20 to 22).

**The price:** the hub itself uses new tools later, usually 13 minutes, at most 20. An urgent repair therefore needs a "switch now" for the main session, which costs refusals as today.

**Hub by the clock:** hardly matters any more once this rule exists (10.0 against 10.2 renewals). `hub-publishes-by-the-clock-stage` can stay set aside.

## The questions

| Question | Answer |
|---|---|
| Are the source texts in the store? | Measured on 28 December: 5,534 of 5,535. The missing one, `🛂️manifest/🤖️generated/🎚️ui-axes/🟦️.ts`, is generated on each machine and ignored by git. The hub would have to put its text there too. |
| Can one disappear too early? | Read: only the compaction deletes texts, and only those that no journal refers to and that are older than 14 days (`retentionDays`). It is on hold now. A version older than 14 days could lose texts, so the hub has to renew the announcement or publish anew. |
| Is a text there in the very moment of publication? | Not observed. The hub can check every checksum before it announces, and wait otherwise. |
| How much does a worker fetch? | Measured for 22 publications: 0 to 4 files after 10 minutes, at most 17 after 30, usually below 105 KB, once 1.4 MB. |
| Files only the hub or only the worker has? | Read: the capture starts at one entry file and follows imports. If every text comes from the hub's list, it arrives at the same set; files only the worker has are never reached. Today's hook for given texts (`proven`) is not enough, because it only replaces broken or missing files. |
| How does the hub know who is ready? | **Corrected 00:57:** it does not know yet. `serving.json` names a version only while a worker is behind; an up-to-date one just says "sealed". Each worker has to report the versions it holds, which is part of stage (a). Closed, silent and stopped machines must not count, otherwise one of them holds up the switch until the limit. |
| Does it touch the protected places? | Not as far as read: `🏛️sealed` and the offload client, not `replica/🧷️sidecars` or `replica/🥾️entry`. |

## What it would take

1. The hub writes a list of path and checksum for the new version and checks that all texts are in the store.
2. A worker builds from that list instead of from its own files, and compares the fingerprint before it uses the result. Its wait for quiet files (90 s and up to 3 min) falls away.
3. The hub switches by the rule above, with a "switch now".

## Open before anybody builds it

- **Trust, for the user:** today a worker builds its tools from its own replicated files. Here it would take the list from the hub. The texts are the same ones that replicate anyway, but the main session has said that questions of tool trust go to the user.
- **Fingerprint on another machine:** it also covers a marker of the compiler. It is made from the version and the bytes of the locked TypeScript compiler (read), so it should be equal where the same version is installed. Compared on 29 December, 03:46: the hub, m10, m16 and m21 have the same fingerprints for all ten tools, and the marker is part of the fingerprint (read). The path of the checkout is part of it too (read): the same files in another folder give another fingerprint. A worker with the checkout in another place would never match, so stage (b) has to compare without the path. Left: m07, m18 and the closed machines.
- **People's machines:** a person's own edit of a tool file would no longer be in the tools of that machine until the hub has published it. For work on the tools themselves there must be a way to use one's own files.

## Limits of the replay

- One evening with many landings. Quiet days have fewer renewals in every way.
- The 37 build times are measured renewals (median 5.8 minutes) and still contain the worker's wait, so the real times are probably shorter.
- "Today" was replayed with fixed build times of 2.5, 4.5 and 8.5 minutes, the other rows with the measured mixture. The comparison is good enough for the direction, not for the decimal.

Scripts: `ready-switch-replay.py`, `hub-clock-replay.py`, `hub-version-fetch.py`.

## Order to build it (main session, 29 December, about 00:55)

After the silent-machines repair and the mesh runs. (b) and (c) do not land before the user has answered the trust question.

- **(a) Observing only, may land by itself:** the hub writes the list and the announcement, each worker reports the versions it holds, the hub notes when 90 % would have been reached. One publisher only.
- **(b)** The worker builds by the list. Before that: the compiler marker compared on all ready machines.
- **(c)** The switch at 90 % or 20 minutes, with "switch now".

## Seen on the hub after the 00:30 window

- Measured: the last landing I looked at was 00:37:16, the hub's new version was published at 00:51:28 (27 changed and 10 new files), 14 minutes later.
- Reported by the main session: its promotion at 00:38:51 waited nine minutes for the lock and ended with exit 1. Measured: `serving.json` of the hub names the same cause, "another promotion holds it", with two attempts failing since 00:47:30.
- **Corrected 01:10, read in the code:** one promotion runs at a time per entry, and the starters do know of each other: background starts share one mark, and a waiting promotion takes over the other one's result if that fits what it asked for. But one that demands the current tree waits only 90 s for the lock (`lock.currentMaximumMilliseconds`), while a promotion took minutes that night. So it gives up although the other one still works.
- Not explained: why the main session's command took nine minutes in all, and which process held the lock from 00:38 to 00:47.
- Measured: worker m08 has been running old tools for 3.6 hours, because its own live files do not pass the checks. In way (b) it would get the hub's text.

## The same idea for single tests (main session, 29 December, 02:08)

A worker accepts a test only when its replica holds everything the hub's replica holds, whatever the test reads. Measured at 02:08: of nine open workers only m10, m16 and m21 were in sync; m07, m18 and m22 had a backlog and gave tests back after 8 to 14 s, or could not start at all.

A list of imports is not enough, because a test also reads data files and lists folders. Way I proposed to remote-cache-exec (proposed 02:19): the worker writes the files still waiting in its queue over the private copy in which a stage job runs anyway, from the store by checksum, deletes included. The copy then holds the hub's state completely.

Measured at 02:18: waiting files m07 890, m18 461, m22 1197, m08 404; of the up to 256 missing texts each machine lists, all are in the store. Open: why the queues are slow (p50 of 2 to 9 minutes from the writing of a file to its arrival in place), and whether the queue can be read as a list. remote-cache-exec looks into it and builds the worker's side after 06:30.
