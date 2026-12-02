# Cargo lane twin wait hung for hours (2026-11-30)

Evidence: `🗑️generated/nested-par/{en1999/q1,vdi3805/q3,din4108/q2}.err`.

## Root cause

1. Dead-holder detection is not the cause. A lane claim is stale when the holder is gone or its pid is reused (`processHolderAliveV1`: pid exists and the creation time matches), a zombie after an overdue heartbeat, or the claim file is unreadable and old; the live markers use the same check (`laneLiveV1`). pid 14195 of the first message was only the holder at that moment. The logs show the same lane `p2a1942` held by pids 14195, 47626, 61765, 66961, 81572 in turn: three parallel runs of one agent in one Cargo workspace have the same owner, workspace, crate key `*` and flavour, so they are twins and queue on one lane. The holder you checked had finished normally.
2. The twin wait (`planPoolAcquireV1` -> `busy` with an id) had no bound and no re-evaluation of its own. The acquirer polled forever, said it once (`reported` flag) and never again. While it waits it holds its memory grant and leases (see the `[capacity]` lines of `q1.err`), so waiters starve the holder and the other runs: the live holder of the lane is itself behind capacity and image-headroom waits. `[repo] still working ... source.served` only names the last phase and says nothing about the lane wait.
3. The reclaim loop does not block: every admission prints `compiler image has ... below the soft threshold`, `another command is already reclaiming` and `not waiting any longer ... continuing` after at most 60 s and carries on. It adds noise and is a symptom: all 4016 units are "held by running compilers" because the lanes `p104e0e` and `p2a1942` have live holders (lane marker, build lease or Cargo's build-directory lock; `profileLivePortV1` -> `laneLiveV1`, which checks pid plus start time, so dead holders are not counted). The waiters keep the image full by holding grants while nothing compiles. The macOS `fixed.dmg` message (55 GiB image, unmap only up to 32 GiB) is an independent limit of the image and does not block.

## Fix

- `🧬️schema/🔣️.json`: `pool.twinWaitMilliseconds` (300000), `pool.twinNoticeMilliseconds` (60000); `poolSameCrates` now names the bound and the liveness basis (pid and start time); new `poolSameCratesWaiting` (every notice interval: seconds waited of the bound, holder, what happens next) and `poolSameCratesGaveUp` (en and de).
- `🧵️lane/🏊️pool/🟦️.ts`: `planPoolAcquireV1` takes `request.twinExpired`; an expired twin wait no longer yields `busy`, the pool grows or reuses a lane like for any other request (the new lane fills from the shared unit cache, the image admission and the duplicate trim still bound the cost). `acquirePooledLaneV1` re-evaluates the wait on every poll, tracks when the wait began, reports the periodic notice and the give-up once, then proceeds. `PoolReportV1` has the two new kinds. A pool that is full without a twin keeps its `poolBusy` message.
- Not changed: the reclaim code (it is bounded and correct; its "nothing reclaimable" is accurate) and the pid plus start time liveness (already in place).

## Tests

- Corpus `🧵️lane/🏊️pool/🧪️tests/🚦️admission/🔣️.json`: new case `twinExpired` expects `new`; the independent Python oracle `🐍️.py` implements the rule.
- `🚦️admission/🟦️.ts`: (a) a claim whose holder pid is gone, and one whose pid is reused (alive pid, creation time a day off), is free at once, the acquirer takes the lane warm and never waits or reports; (b) the bounded wait: first message with the bound and the holder pid, the notice after the notice interval, the give-up and a new lane after the bound although the holder lives, messages in en and de. With the old code (b) never acquires.
- `repo test-file` results: admission 12 pass 0 fail; pool-model 6 pass; pool-claims 8 pass.
