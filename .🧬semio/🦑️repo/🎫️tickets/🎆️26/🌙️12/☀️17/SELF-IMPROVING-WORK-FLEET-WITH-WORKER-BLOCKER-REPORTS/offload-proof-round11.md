# 🛰️ Offload proof and timing (round 11, 12-20)

**Status: not proven.** Required: a passing small test on three workers with the normal command. Reached: one (g1-m11).

## Runs that executed on a worker
| Run | Worker | Request | Total | Worker | Result |
| --- | --- | --- | --- | --- | --- |
| 20261220T183732596Z-12025-qzascy | g1-m11 | 1024 MB | 166 s | 91.3 s | blockers unit test, 9 pass |
| `W2.log`, 20:01 to 20:05 | g1-m11 | 768 MB | 212 s | 132.8 s | blockers unit test, 9 pass |
| 20261220T185553317Z-83511-df64zt | g1-m15 | 1024 MB | 205 s | not recorded | 8 pass, 1 fail: no `jsonschema` in that worker's Python (g1-server-1177) |
| 20261220T190550293Z-25884-y2lsqy | g1-m15 | 1024 MB | 125 s | not recorded | dedicated-policy, exit 1, no reason in the output; the same command passes here (3 pass, 22 s) |

An earlier success on g1-m11 (19:36, 245 s) was started from a prepared copy of the client and does not count. Its extra fix (queue timeout is momentary) was not used in that run.

768 MB is enough for this test: the run at exactly that size passed.

## Where 132.8 s on g1-m11 went (run at 768 MB, from the worker's own log)
| Part | Time |
| --- | --- |
| Waiting to grow the launcher's reservation from 418 to 2048 MB, and promoting the first entry (116 files) | about 37 s |
| Promoting nine more entries of the same tree, about 1000 to 4700 files each, one after the other | about 33 s |
| `test-file` on the worker, snapshot checks included | 14.2 s |
| The test | 0.6 s |
| Not itemised in the log (waiting for the requester's cut, capture of the source snapshot, start-up) | about 49 s |

Before the worker started its 132.8 s, about 80 s of the 212 s passed: preparation here, queueing, and waiting on the worker after it had accepted.

Promotion is repeated because the live tree changed; whether a second run with unchanged sources is faster is **not measured**: no second run on g1-m11 got through.

## Why the other attempts failed (19:40 to 20:14)
- Queue time ran out: m02, m07, m08, m14, m18.
- Too little room: m02, m07, m14 (1015 of 1024 MB), m18.
- Refused only after accepting: m15 and m11 (checkout behind, not ready), m14 and m18 (memory).
- Not available: m12, m16, m20 (preparing), m13 (loop failed), m10, m15, m17, m21 (no registration at times).
- About 20:05:33 to 20:05:48 this machine had no usable replica cut, so no run could start.
