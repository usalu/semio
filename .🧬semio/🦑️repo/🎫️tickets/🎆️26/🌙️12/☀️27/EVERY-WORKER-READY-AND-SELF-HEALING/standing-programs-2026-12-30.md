# 🧍️ What our own programs hold on g1-m17 and g1-m21, 30 December 2026, 14:20

Read from the published records (`memory.json`, `grants.json`, the one-minute history); nothing was touched. A machine publishes only its 8 largest programs by name, so the small ones are counted, not named.

| Kind, largest first | m17 | m21 | Since | What it does or waits for | How sure |
|---|---|---|---|---|---|
| Small programs of `repo` calls, together | 87, 9.0 GB | 53, 5.5 GB | grew 05:00 to 09:10 (m17), 04:00 to 09:35 (m21), hardly fewer since | see the next three rows; about 105 MB each | measured |
| – of these: calls in the machine's memory queue | 13 calls, about 26 programs, 2.8 GB | 15 calls, about 30 programs, 3.1 GB | queue never empty since 02:32 (m17), 04:07 (m21) | wait for memory | number of calls measured; two programs per call from m10 and the steps of the history |
| – of these: named single ones | 1: dependencies, 1.3 GB, 14:06 | 4: two task runs and one other (06:12, 06:24), graph service or utility (06:43), 1.2 GB | | work or wait, not known | named |
| – the rest | about 60, 5 GB | about 19, 1.2 GB | | not known: starters of the servers below, calls that ended but did not return, calls that wait for something else than memory | open |
| Servers `repo dev mcp stdio os` of the AI app's sessions | at least 6 of 11, 2.7 GB for the 6 | at least 4 of 15, 1.0 GB for the 4 | 29 Dec 13:28 and 30 Dec 02:26 (m17); 29 Dec 13:49 to 30 Dec 09:17 (m21) | serve an open session; each also holds a memory grant | named; the total of 11 and 15 are all scripts |
| Playground build with a server | 1, 370 MB | 1, 95 MB | 06:02 (m17) | serves | named |

## What it shows
- **The waiting calls hold what they wait for.** About 3 GB on each machine. m21 has 4.2 GB available, of which 2 GB is the floor and 2.2 GB is held back for the machine's own work: nothing is left to give, so for four hours almost nothing ran there while 15 calls waited. My own small read-only query was refused for the same reason.
- **They belong to the AI app's sessions.** On m10 and m11 that app disappeared at 14:19, and within 20 seconds the queues went from 15 to 0 and from 9 to 0, the programs from 30 to 1 and from 33 to 16; the swap in use fell by 3.2 and 2.8 GB. Who closed the app is not known.
- **On the other machines** the queue is 0 to 2.

## What is not known
- Who stands first in the queue and how much it wants: only the number is published.
- Whether calls of m17's rest are finished and hang (`finished-run-returns-stage`, live since about 13:00; m17's tools are of 07:04, so it is not in effect there).

Script: `standing-programs.py <origin>...`

## Do the callers still want the answer? (14:50)

**There is no limit.** The policy says it itself: "a request that fits the host is never refused: it keeps waiting with progress reports". The 30 minutes of `starvedMilliseconds` end only a request that can never fit the machine; `staleMilliseconds` (6 h) was not followed further.

**Sure lower bounds**, from the published depth of the queue (depth at the start of the window minus every fall seen in it; `waited-too-long.py`). Most calls at once that had waited longer than the limit, 30 December:

| Over | m10 | m17 | m21 | m11 |
|---|---|---|---|---|
| 30 min | 19 (08:58) | 16 (10:50) | 17 (09:57) | 15 (10:45) |
| 1 h | 13 | 10 | 17 (11:00) | 7 |
| 2 h | 4 | 3 | 16 (11:42) | 0 |
| 4 h | 0 | 0 | 7 (14:00) | 0 |

m08 had 20 over 30 minutes on 29 December, 14:59. Elsewhere 0 to 7. So a limit of 30 minutes would have ended these calls, at least; how many different calls that is over the day cannot be told. Whether their callers had gone on is not published; `callerAlive` of the new record says only whether the caller's program runs.

**m17, 14:22:** the AI app is gone there too, the queue fell from 13 to 1 within seconds.

**fseventsd:** m10 from 23.5 to 4.2 GB, m11 from 7.6 to 3.6 GB. It kept its process number of the start of the Mac (104), or a low one (549), so it was most likely not restarted but gave the memory back when the app's watching ended. The hub runs such apps too (fseventsd 51 GB at noon). Two cases, not a proof.
