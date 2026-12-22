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

## After the round 11 landing (12-21)
All runs used the normal command `repo fleet run --on <worker> test-file 🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/🧪️tests/🔬️unit/🟦️.test.ts`. None of them ran the test.

| Time | Worker | Run id | Duration | Result |
|---|---|---|---|---|
| 02:49:46 | g1-m11 | 20261221T014946365Z-10434-hpm9o0 | 49 s | exit 2, refused after accepting, by not-ready |
| 02:50:35 | g1-m14 | 20261221T015035610Z-17554-ui49yv | 21 s | exit 2, no ready checkout candidate: loop-failed |
| 02:50:56 | g1-m02 | 20261221T015056575Z-18160-e1rrz4 | 35 s | exit 2, queue-timeout |
| 02:54:32 | g1-m11 | 20261221T015432259Z-45765-m1weqd | 42 s | exit 2, refused after accepting, by not-ready |
| 02:55:14 | g1-m02 | 20261221T015514866Z-47164-c6z1vg | 53 s | exit 2, queue-timeout |
| 02:56:17 | g1-m11 | 20261221T015617781Z-49761-q049ty (wire) | about 30 s | exit 2, refused after accepting, by not-ready |

### Why g1-m11 accepts and then refuses
- **Readiness says ready.** At 02:53, `repo fleet why-not-ready g1-m11` said "reports setup ready and is registered with the scheduler". The record says `state: ready`, `refreshing: true`, stage repo-mcp, and the text "the worker keeps serving and stays ready unless this check fails". That refresh started at 02:48:48, when the readiness process restarted. At 02:56 it was 10 attempts in, at a peak of 8209 MB on a 16 GB machine, with the tail "[repo] still working after 3170 s".
- **The worker refuses at `begin`.** The scheduler log on g1-server shows the actual reason, cut off at the front: `scheduler refused: … by …-97407: not-ready (…50445Z-14736-s4bnnw ended with exit code 1: …)` at 01:55:14Z, and the same at 01:56:45Z.
  - The text in brackets is the detail of `refusal.implementation`: "the sealed implementation of this machine is not the one of its replica and could not be promoted". So the checkout worker tried to promote the implementation of its new replica cut (round 11) and the promotion exited with 1.
  - This is the first check in `createCheckoutTestsV1.begin` (`🔬️checkout-test/👷️worker/🟦️.ts`, `sealed.ready`). It runs before the readiness check and before any job-specific check.
- **Round 11 code at that moment?** No. g1-m11's agent role (pid 97407) had started at 02:45:23, before round 11 reached the journal at 02:46, so it served with old code and refused because the new tree's implementation could not be promoted. What round 11 changed on g1-m11 was its tree, which caused the promotion attempt and the repo-mcp refresh.
- **The reason is lost on the way to the client.** The worker returns the full bilingual message as `status.message`, the scheduler shortens it in its log, and the client prints only "by not-ready". This is part of g1-server-1179 (failure without reason).

### The gap in the rule
Three verdicts disagree during a refresh:
1. The readiness record and `why-not-ready` say ready, refreshing.
2. The scheduler places the job, because the load report has no notion of the implementation.
3. The checkout worker refuses every request whose cut needs an implementation it cannot promote right now.

So "refuse before accepting" fails while the implementation lags behind the tree. That happens after every TypeScript change to the closure, on every worker at once.
