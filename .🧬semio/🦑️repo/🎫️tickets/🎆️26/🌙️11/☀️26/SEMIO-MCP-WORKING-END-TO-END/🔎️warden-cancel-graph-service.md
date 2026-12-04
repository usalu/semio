# Warden Cancelled the Graph Service of a Starting Build

## Evidence
Source: `~/Library/Caches/semio/host-capacity/warden/` (`alarms.jsonl`, `cancelled/<pid>.<start>.json`, `warden.log`).

| Time | pid | Kind | Reason | Level | Host |
| --- | --- | --- | --- | --- | --- |
| 11:10:00 | 57907 | bun-eval (the graph service, 259 MB, 2 s old, parent 57720 detached, ppid 1) | unadmitted | danger | 2883 MB available, pressure warn, headroom 3866 MB |
| 11:11:20 | 60068 | bun-eval (the graph service, 256 MB, 27 s old) | unadmitted | calm | 7034 MB available, pressure normal, headroom 8017 MB |

Build 34 and build 35 were the two victims: the "cancelled 1 of its processes" is the `bun --eval` process that hosts the repo graph service the build had just spawned detached.

## Cause
1. The service is started detached (`spawnDetachedV1`), so it has no ancestor holding a capacity grant. `bun --eval` is a kind with `admission: 512`, so the warden classes it as an unadmitted heavy tree.
2. The service writes its standing (infrastructure) claim only in `start()`, after module load and `listen()`, so for the first seconds (and while source capture keeps the loop busy) no claim exists.
3. The warden then books a "lent" claim at the capacity gate for the tree. The gate queues it behind the waiting 4 GB edit-health, gc and typecheck requests and refuses it. After `unadmittedClaimSeconds` (20 s) the tree is `refused`, and `decideHostWardenV1` cancelled any `refused` tree at any level, `calm` included. At danger it cancelled even a still `claiming` tree at once (the 2 s case).
4. The concurrent catalog generate run made the host swing between warn and normal, so the second run's service always died while the first one read its graph. Not a memory spike: the 66 % free reading was the calm host the policy ignored.

Verdict: not justified. The first kill happened at pressure warn with 2.8 GB available (danger by the headroom line, but a 259 MB process frees nothing against it and is infrastructure). The second was at a calm host with 7 GB available: a refusal by queue priority was read as "the host cannot carry it".

## Fix
- `🛡️warden/🟦️.ts` `decideHostWardenV1`: an unadmitted tree is cancelled at danger, or at guard when refused. A refusal on a calm host is a queue, never a reason to end work. Mirror in `🧪️tests/🐍️.py` (third-party-free reference) and regenerated `🧫️fixtures/🔣️.json` (calm refused: no action; guard refused: cancel).
- `🛡️warden/🔁️loop/🟦️.ts` `flagUnadmitted`: every pid holding a fresh claim counts like a waiter, so a tree whose ancestor (or itself) holds a standing claim is admitted, not unadmitted.
- `🏗️composition/🌐️host/🟨️.mjs` `spawnHostServiceV1`: the spawning client writes the standing claim for the detached service pid immediately, at its measured need (`serviceStandingGrant`), instead of waiting for the service's own first tick.
- Tests in `🧪️tests/🟦️.ts`: calm refused tree untouched, guard refused tree ended, service host untouched on a calm host, service with a fresh claim never claimed or ended at guard, the same without the claim ended.
