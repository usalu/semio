# A slow hub costs builds on the workers (28 December, 02:40 to 03:00)

**Measured, minute rings of the store, 16 workers with traffic, `cache.refused.timeout`:** 01:40 to 02:15 about 450 (12 a minute), 02:40 to 03:00 about 3,540 (177 a minute, 14 times as many). Most: m16 718, m17 586, m10 390, m02 385, m20 318, m22 233, m21 316, m06 296. The counter does not say whether a lookup, a download or an upload ran out of time.
**Read:** a lookup without an answer (3 s an attempt, up to 12 s) is written down as `miss` and the unit compiles at home; one timeout makes other compiles on that machine skip the cache for 15 s.
**Not known:** how many of the 3,540 ended in a build at home.
**The hub at 03:01, one look:** load 115; `git` 318 % CPU in 29 processes, `bun` 186 %, `nfsd` 82 %, the replica 29 %. The six large git calls (status, ls-files, diff, fetch over the whole checkout) belong to GitKraken (4) and to the Claude app (2). Disk about 35,000 small operations a second at 02:51.
**Repair:** `slow-answer-is-not-a-miss-stage` (being written). It does not make the hub faster.

**03:12 to 03:40, a fault of ours:** a test of `compiler-volume-clears-before-waiting-stage` (pid 43169) looped without end in the scratch copy and took 45 GB. Swap 4.8 GB (02:51) to 15.8 GB (03:40), disk of the hub down to 22.7 GiB (03:38:52). Ended by us at 03:40:28; the disk was back at 34 GiB within a minute. It explains the wait for memory of the type checks since 03:12, not the load since 02:40. Since then: a time limit that also ends the child, and a memory limit of 2 GB for every scratch run.
A clean-up of the build caches started because of it at 03:40:56 (22.61 GiB free, reserve 27.79, 10.18 GiB asked), seconds after the room had come back.
Cause: a mutation run, with the refusal of the impossible taken out of the scratch copy; the test's doubles had no end, and the time limit ended bash but not its child. The source itself was not in that state. Since 03:44 every scratch run goes through `run-limited.py` (booking, 4 GB, time, whole process family).

The clean-up it triggered ended at 04:05:33 after 24 minutes: 7.37 GB (7,370 MiB) from the cache store (34,607 entries), 1.62 GiB old run records, about 0.1 GiB else; free 37 GiB. It ended with code 1 because about 30 test leftovers below `.cache/scratch/*-process-*/` (`so-*`, `dep-purge-*`, `member-providers-store-*`) cannot be deleted (EACCES).
