# Graph reads that failed the `workspace` stage (28 December 2026)

Sources: `/Users/Shared/semio-store/v1/origins/<machine>/` (`ready-timings.json`, `ready-log-workspace*.txt`, `service-failure*.txt`), live code, git history (read only). Times are the hub's local time.

## A. `ENOENT ... lstat '.../📋️forms/🌐️site/🔣️.json'`: repaired on live, nothing built

- Read: `resolveDevContributionFile` (`💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts`) resolves the `site` that the forms contribution (`✏️s/🧑‍💻dev/🎭️variants/📋️forms/🧬️schema/🔣️.json`) declares.
- Measured: the contribution was written 27 Dec 06:11. The folder `🌐️site` was born 28 Dec 05:20:34. Commit `5b95ae54f99` (28 Dec 03:27) holds the contribution with `site` and no `🌐️site` file; `9351e548c80` holds both.
- Measured: every one of these failures is older than 05:20 (last one 28 Dec 03:04, g1-m21). g1-m07 met the same ENOENT on the live tree (27 Dec 16:15), not in a lane. No such failure afterwards.
- Inferred: a half-landed change (declaration without its file). The lanes copied the tree faithfully; no lane lacked a file its manifest listed. All `site`, `viteConfig` and `browserEntry` paths of the 28 variant contributions exist now.
- Left as is: the error reaches the user as a raw ENOENT of the resident service, without naming the declaring contribution.

## B. `The sealed host implementation digest disagrees`: repaired on live, nothing built

- Read: `validateHostPartitionIdentityV1` compared the door digest with the implementation, while a pinned client's implementation is the partition group digest (`pinnedHostIdentityV1`), so every pinned run that reached the service failed.
- Measured: commit `5b95ae54f99` has `if(door!==implementation)`, live has `if(group!==implementation)`; file time 28 Dec 03:59:47, with `🏡️resident/🧪️tests/🆔️host-identity/🔣️partition-identity.json`. Last failure 28 Dec 03:35 (g1-m21); none afterwards.
- The identity check is not weaker: partition and door are each still checked against their claimed digests.

## C. `The graph read on the source snapshot cannot continue`: defect on live, stage `graph-refresh-reached-stage`

Causes (read; the failing log of g1-m15, 28 Dec 18:41, shows no second capture):

1. `📸️snapshot/🟦️.ts` registered the refresher only when the command was `run`, never `run-many`.
2. `requestPlanV1` replaces a snapshot only for one unbatched target (`snapshotRetryAllowedV1`); `run-many` asks one batched plan per target or one plan with many targets. Nothing above it replaced the snapshot.
3. The refresher wrote the new receipt only into the door's environment; the planning side works on a projected copy (`scriptInvocationEnvironment`), so asking again would have bound the old cut.

Change:

- `📸️snapshot/🟦️.ts`: register for every `digest` command of the snapshot policy; offer the replacement once (the refresher unregisters itself when used); write the new receipt into the environment that asks, too.
- `🧭️invocation/🛰️plan/🟦️.ts`: when the whole plan of a command ends in `snapshot-stale` and a refresher is registered, replace the snapshot once (the existing bilingual messages say so) and ask every target again in a new batch. All plans stay on one snapshot.
- Tests: `🧭️invocation/🧪️tests/📌️per-target-plan/` (`🔣️stale-refresh.json`, three cases) and one case in `📸️snapshot/🧪️tests/🟦️.ts`.
- The existing per-target harness inherited a sealed pin from the test runner and failed all its cases with the B message; it now drops `SEMIO_SEALED_*` from its environment.
- `graph-refresh-reached-red-stage` is the tests without the change; it must never be landed.

Not verified: the replacement capture demands a consistent cut; on a tree that keeps changing it can refuse with its own message instead (behaviour `run` already has).

## Test results

| Run | Exit | Result |
|---|---|---|
| red, `📸️snapshot/🧪️tests/🟦️.ts` | 1 | 56 pass, 2 fail: the new run-many case (refresher not registered), and once `a successful root run whose live tree drifted` (passed in the green run) |
| green, `📸️snapshot/🧪️tests/🟦️.ts` | 0 failures | 58 pass |
| red and green, per-target file, first run | 1 | 5 of 5 failed on the inherited pin, so no proof either way |
| red and green, per-target file, repeated | none | NOT RUN: queued for a hub slot from 28 Dec 22:08 to 29 Dec 00:45 behind the other steps of this session, then withdrawn |
| `type-check-stage.ts graph-refresh-reached-stage` | 0 | new errors 0, old 18 |

To finish the proof before landing: `ONE_SLOT_RANK=5 python3 -I T/one-slot.py timeout 2700 bash <T>/graph-reads-plan.sh` (red stage then green stage; logs `graph-reads-plan-<stage>.log` in `<T>/🗑️generated`). Expected: red fails `split-replaces-once` and `split-still-stale`, green passes all five.

Not run: the whole repository suite, workers, the `quiet-service` and `snapshot-missing-module` tests, the existing host-identity test of B, a real `repo run-many` on a stale cut. Nothing here ran compaction or wrote the real store.
