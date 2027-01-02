# 👁️ What a restart of `fseventsd` does to people's files

1 January 2027, 18:50. By reading only: source, published records, the Macs' own logs as far as the mesh shows them, and the hub's log. Nothing was restarted. Each statement is marked: **read**, **measured** or **inferred**.

## Verdict
- **g1-m16: restart the service `fseventsd`, as the first Mac. g1-m15 only after g1-m16 was good for half an hour. Never restart the whole Mac** while today's sync program runs.
- **Before it:** a fresh whole look (`secure-unsent.py look m16`, five minutes; m15 eight), finished at most ten minutes earlier, and the person there has saved and pauses for five minutes.

Only an administrator can do it: `sudo killall fseventsd`, by the user.

## 1. What our sync does when its stream breaks
Places below `🤝️shared-worktree/🔁️replica/`. The running program of 21 December contains the same notices and limits (**measured** in the program file); that it behaves like today's source in every detail is inferred.

| Case | What happens | Where |
|---|---|---|
| macOS says that events were dropped | whole walk of the tree as soon as possible | `👁️watcher/🍎️fsevents/🦀️.rs` `deliver`, `🏃️daemon/🦀️.rs` `seen.full` |
| The stream falls silent without a word | noticed by a probe: once a minute it writes a file below `.git/objects` and waits for its event. Two misses: stream closed, a new one opened, at most once a minute | `🏃️daemon/📡️tiers/🦀️.rs` `probe`; limits in `🎣️tiers/🦀️.rs` |
| Single events get lost, the probe's arrive | **not noticed** | the same |
| In every case | recently used folders every 30 s (1.5 s while the stream is unproven), known files and the whole tree in turns, without any event | `🏃️daemon/📡️tiers/🦀️.rs` `recent`, `files`, `sweep` |

So a change may go late, but is not missed for good. A new stream does not order a whole walk by itself; the next one comes in its turn.

**The price of a new stream:** the sync notes "resumed". Until an applied file has been seen again, a local text whose file time is older than its base counts as stale: it is set aside into `lost`, and the fleet's text is restored (`🔄️engine-refresh/📮️publish/🦀️.rs`, `!continuous && stale_by_stamp`). It is kept there, but it vanishes from the person's folder. Hence the pause and the look before.

**Two real cases:**
- **Hub, 30 December, 15:01:04:** the service was started anew (**measured**, start time of the process). Before it the stream had been reopened three times in three minutes; afterwards not once in the next half hour, and sending went on. Of 8,702 rows in the hour after, 8,294 were new git objects; none stood on another base. Who restarted it is not recorded here.
- **g1-m16, today 18:37:49:** the stream was dead by itself, up to 7 misses, and live again at 18:40:36 without anybody's help.
  **Added 18:50:** it was not once. Between about 18:42 and 18:47 the sync there reopened its stream four times; dead again 18:46:32, live 18:47:42, a miss again at 18:49. So g1-m16 hears its file events badly right now, and edits there leave late. Since when is not known; its log goes back only minutes. The other three with a large service (m15, m17, m07) were live the whole time. Followed in `event-source-2027-01-01.log`.

**A restart of the whole Mac is something else:** the sync process starts anew. After such starts Macs of ours received, but sent nothing any more. So no.

## 2. g1-m10 on 30 December, 18:50 to 19:30
- The Mac has run since 22 December. Its event stream counts as live without a break since 30 December, 16:30:53. So at 18:58 neither the Mac nor the sync started anew, and the stream was not away long enough for two misses.
- Our programs there did not go: 33 at 18:40, 38 at 19:00. Swap 18.2 to 1.7 GB.
- **Sent:** 69 rows. 64 on the right base, 4 new files, **1 on another base**: `ui/…/🔺️cone/🟦️.test.ts`, 19:01:54, over a text of g1-m16 of 18:35:21. None brought back an earlier text. 28 of 79 paths went out more than once between 18:30 and 20:00, mostly reports being written. **Whether something went late cannot be told:** the rows carry no file time.
- Role starts of that evening: not recorded any more.
- **What emptied the memory is still not known.** That it was the service itself is inferred from its size before.
- **A correction to my page of 30 December:** I had written that the service gave back 19 GB when the AI app was closed at 14:19. Its listed size fell then, but the swap in use hardly did (14.6 to 14.0 GB). So that is no proof that ending an app helps.

## 3. Who of ours opens streams
| Who | Streams | Closes it |
|---|---|---|
| Sync | one on the whole tree | yes, when reopening and when ending |
| Change journal (resident watcher) | one process for all workspaces of a user | by its description; not checked further |
| Graph service | one watcher per workspace | on closing the service |
| Node programs that watch | one small canary folder each, beside what they watch | with the last watcher |
| git's monitor | one per checkout with it switched on; 8 on the hub now | our build agent bounds their number |
| Tool servers of the sessions | I found no stream in their source | – |

All **read**, by search, not by a full audit. How many streams are open on a Mac is published nowhere, and only an administrator can list them. If a program ends, macOS drops its streams; so a stream stays only where the program itself stays. **The suspicion that our sessions leave streams behind is neither shown nor refuted.** AI apps watch folders with code that is not ours.

## 4. Found on the way, and perhaps more important
The sync also notes "resumed" when one of its rounds takes longer than two minutes (cause "gap"). Counted in the logs the Macs show:

| Mac | Unsent texts | "resumed (gap)" per hour |
|---|---|---|
| g1-m15 | 2,725 | 9 |
| g1-m21 | 1,629 | 23 |
| g1-m10 | 853 | 15 |
| g1-m07 | 605 | 19 |
| g1-m01 | 249 | 8 |
| g1-m16 | 42 | 0 (two from the dead stream) |
| g1-m18 | 38 | 0 |
| g1-m14 | 6 | 0 |

The five Macs on which work gets stuck are exactly the five with these gaps. The logs cover 40 minutes to 2 hours, on m14 and m16 only 3 to 5 minutes. **That one causes the other is not shown;** slow rounds may cause both. It explains at most changed files, by the rule above; for new files I see no way from it.

## 5. A restart of a whole Mac, seen for real: g1-m21, 1 January, about 22:28:40
Somebody there restarted it after nearly two hours of standstill. Nobody of ours, and no healer, had ordered it.

| | Before (last records 20:34 to 20:42) | After (22:30:51 to 22:33:14) |
|---|---|---|
| Swap in use | 44.3 GB | 0 |
| Memory pressure | critical | normal |
| Memory available | 2.6 GB | 5.2, then 5.8 GB |
| Programs not ours | 59 GB in 826 | 5.7 GB in 659 |
| `fseventsd` | 4.9 GB | below 4 GB, not listed |
| Free disk | 101 GiB | 185 GiB |

- **84 GiB of disk came back.** Swap files explain about 41 of them. What the rest was is not known.
- **The sync started anew at 22:29:10 and sent nothing.** Its ground was "basis": it had not yet checked its state against the journals, and then it publishes nothing (read in the source). Two minutes after the start my guard switched it off. Whether the ground would have become "ok", and it would have sent, is therefore not known.
- **Nothing was lost as far as we can see:** 564 texts written since the last look were secured at 22:31:00, before the sync was off and with nothing sent.
- For g1-m15 and g1-m16 this changes the verdict only in one point: a restart of the whole Mac does free swap and the service. The price stays, that its sync is off afterwards.
- **Corrected 22:55:** "basis" is asked only after "sealed" is passed. So g1-m21 would probably have begun to send once it had checked its state; my guard prevented that. "After a start Macs send nothing any more" holds only for those that stand on "unsealed".
