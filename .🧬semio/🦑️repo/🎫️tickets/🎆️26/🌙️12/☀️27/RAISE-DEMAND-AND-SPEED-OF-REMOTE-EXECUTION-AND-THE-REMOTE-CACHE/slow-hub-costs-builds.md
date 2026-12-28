# A slow hub costs builds on the workers (28 December, 02:40 to 03:00)

**Measured, minute rings of the store, 16 workers with traffic, `cache.refused.timeout`:** 01:40 to 02:15 about 450 (12 a minute), 02:40 to 03:00 about 3,540 (177 a minute, 14 times as many). Most: m16 718, m17 586, m10 390, m02 385, m20 318, m22 233, m21 316, m06 296. The counter does not say whether a lookup, a download or an upload ran out of time.
**Read:** a lookup without an answer (3 s an attempt, up to 12 s) is written down as `miss` and the unit compiles at home; one timeout makes other compiles on that machine skip the cache for 15 s.
**Not known:** how many of the 3,540 ended in a build at home.
**The hub at 03:01, one look:** load 115; `git` 318 % CPU in 29 processes, `bun` 186 %, `nfsd` 82 %, the replica 29 %. The six large git calls (status, ls-files, diff, fetch over the whole checkout) belong to GitKraken (4) and to the Claude app (2). Disk about 35,000 small operations a second at 02:51.
**Repair:** `slow-answer-is-not-a-miss-stage` (being written). It does not make the hub faster.
