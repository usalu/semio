# ⏱️ How long a landing needs to each machine, 30 December 2026, 06:50

**Measured** with `arrival-delay.py`: files the hub published, still the newest text, publishing time against the write time on the machine. Two samples: 24 files over 24 hours, 23 files from 00:03 to 06:20. "Slow" = more than 10 minutes. Causes: the length of the rounds is measured, the reason is marked where inferred.

| Machine | 24 h: half within | 00:03 to 06:20: half within, slowest, slow | Now | Cause |
|---|---|---|---|---|
| m07 | 8.6 min | 16 min, 57 min, 15 of 21 | nothing waiting | **always slow; cause not known.** It holds no new files back, its rounds are short now |
| m18 | short, but 4 slow | 24 min, 85 min, about 12 of 15 | 549 waiting | rounds of 165 s, 151 s of them for its own sending |
| m15 | 0.1 min | 16 min, 108 min, 13 of 20 | 282 waiting | rounds of 218 s, 201 s for its own sending |
| m03 | 0.1 min | 17 min, 101 min, 12 of 22 | 194 waiting | rounds of 56 s, 50 s for its own sending; load 26 on 10 cores |
| m20 | 0.1 min | 15 min, 130 min, 11 of 19 | nothing waiting | slow from about 02:00 to 06:00; it sends nothing. 8 GB free. Cause not known |
| m21 | 0.1 min | 0.2 min, 56 min, 3 of 20 | 601 of 16,503 waiting files ready | since about 05:20: the burst below, 25,078 new files held back, rounds of 215 s |
| m06 | 0.9 min | 0.9 min, 37 min, 2 of 18; 4 not there | 10,583 waiting | since about 05:20: the burst below, 10,221 new files held back |
| m08 | 2.4 min | 2 min, 15 min, 1 of 22 | 771 waiting | - |
| m10 | 0.1 min | 0.3 min, 3 min, none | nothing waiting | - |
| m01, m02, m11, m14, m16, m17, m22 | 0.1 to 0.3 min, one file at 16 min everywhere | not sampled | nothing waiting | - |

## The burst from 05:12 to 05:50
The hub sent 63,581 files below `.git/objects` today, nearly all in these 38 minutes. The largest day before was 41,325 (23 December). The sync has distributed git objects since November (485,858 entries, 21 GB), so it is no accident; it follows a large `git add` on the hub (its index was written at 05:16; inferred: GitKraken, which is the user's). The project rules say that `.git` is never shared. That contradicts what the sync does; somebody has to decide which is meant.

## Cause of the long rounds (07:20)
- **Measured** (slow-turn lines in the machines' logs): sending takes 85% (m18), 83% (m15) and 75% (m03) of the slow rounds, up to 249 s, with 0 to 17 files sent. Git's questions are limited to 10 s a round.
- **Read in the source of 21 December, fits the times, not measured on a worker:** when the text of a waiting file is already in the store, `stored_shas` and `path_journal` each read every journal of every machine from the network store (274 files, 379 MB, 45% of the entries git objects), again in every round; `history_holds` once more per file.
- **m07 is not always slow:** until about 06:35 its files took 3 to 16 minutes, since then 0 to 1; its rounds take 2 s now. Same cause: inferred.
- **Cure:** keep the index and read only what was added. Live's text still builds it new in each pass. The newest text of the new sync program (`next-binary-rounds-stage`) keeps it; not compiled yet. change-sets agrees with the cause.
