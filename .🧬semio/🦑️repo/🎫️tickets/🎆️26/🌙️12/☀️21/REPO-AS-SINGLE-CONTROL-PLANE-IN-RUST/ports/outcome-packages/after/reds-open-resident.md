# Open resident reds: verdicts by reading

23 December, 19:53. Nothing was run. "Read" means seen in source, patches or logs. "Inferred" means a hand trace.

`R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident`, `pool` = `R/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs` (as of 19:46; other sessions edit it, so go by the quoted text if line numbers moved).

| Hash | Verdict | Certainty | Already covered by | Cause |
|---|---|---|---|---|
| 1f53e39e | test | 90 % | nothing | The third case expects the worker slot to be held while capacity is reserved. The pool takes the slot after the grant, and `⏳️queue-progress` (same commit, green) demands exactly that. |
| 66851131 | **product** (race) | 85 % | nothing | A run-alone load gives up its "alone" ownership during a restart, so the waiting load can overtake it. The test then answers the wrong worker. |
| ac697553, two cases (never grantable, cut peak) | test | 85 % | `service-reds-3/stale-grant-cases`, **not live**; `resident-fixtures`, live | The load now runs alone or is parked, instead of failing fast. |
| ac697553, third case (2048 < 3019) | test | 75 % | nothing | A run-alone ask has a minimum of 2048 by design; the test reads the last ask. |
| 13e1636d | test | 85 % | `service-reds-2/reservation-shrink`, live; 8/0 in `service-final` | The retry books measured × 1.25 = 2327. The old "> 3600" assumed a larger first booking. |
| 41a35690, growth the gate cannot answer | **product** (two faults) | 90 % | `service-reds-3/regrow-books-need`, live; `service-reds-3/lapsed-growth-counts`, **not live** | The lapsed growth forgot the measured need (fixed) and is not counted in `overGrant` (patch waiting). |

## 1f53e39e `🪑️slot`

Read:
- `pool:282` waits for room only if `!fits()`. `pool:324` reserves. `pool:335` does `active++` after the grant. Before c7d39e7de94 the slot was taken first.
- Test `🪑️slot/🟦️.ts:78-91`: the first load's reservation never resolves and it expects `active:1, queued:1` and a `queued-pool` row for the second.
- `⏳️queue-progress/🟦️.ts:133-156`, "host admission waiting does not occupy a worker or duplicate a shared scan": `active:0, queued:1` in the same state. Added by the same commit; 10/0 in `service-final`.

Inferred: with `active` still 0, the second load also goes straight to `reserve`, never reports `queued-pool`, and `queued.promise` never resolves.

The earlier concern (loads reserve beyond `maximum`): several loads can indeed hold a reservation request at once, but no more than `maximum` workers run. `pool:335` is preceded synchronously by a `fits()` check; a late grant is released and the load queues.

Repair, third case of the test only:
- Title, old: `a selected read cannot reach its worker while the sole slot waits for whole-read capacity`
  new: `a selected read and a whole read wait for capacity without holding the sole slot, and cancelling one leaves the other`
- old: `queued=Promise.withResolvers<void>(),whole=`
  new: `again=Promise.withResolvers<void>(),whole=`
- old: `db=new Database(":memory:");` (this case only) new: `db=new Database(":memory:");let asked=0;`
- old: `record.run("reserve");entered.resolve();`
  new: `record.run("reserve");(asked++===0?entered:again).resolve();`
- old: `{signal:selected.signal,onProgress:(_ms:number,detail?:{decision?:{key:string}})=>{if(detail?.decision?.key==="queued-pool")queued.resolve();}});`
  new: `{signal:selected.signal});`
- old: `await queued.promise;expect(pool.stats()).toMatchObject({active:1,queued:1,started:0});`
  new: `await again.promise;expect(pool.stats()).toMatchObject({active:0,queued:2,started:0});`
- old: `.all()).toEqual([{kind:"reserve"}]);`
  new: `.all()).toEqual([{kind:"reserve"},{kind:"reserve"}]);`
- old: `expect(pool.stats()).toMatchObject({active:1,queued:0,started:0});`
  new: `expect(pool.stats()).toMatchObject({active:0,queued:1,started:0});`

Side finding (read): `occupiedPhase` (`pool:109`) can now only say `starting`, `worker` or `mixed`, so the texts `host-slice-owners-queued-pool-capacity`, `-predecessor` and `-warden` are never shown. They are left over from the old design.

## 66851131 `🪦️slice-slot-leak`, run-alone case

It failed in `first-look-tests` (30 s) and passed 4/0 in `service-final`. The test did not change and no patch touches this path: it is flaky.

Read:
- `pool:251` `releaseSlot` sets `aloneBy=undefined`. It runs on every restart, not only at the end.
- `pool:278` is the only thing holding other loads back; `pool:334` sets `aloneBy` again only after the next grant.
- Test line 20: restart backoff 10 ms, heartbeat 20 ms. Lines 63-68: it kills the alone worker of load A while load B waits, and takes the next worker to be A's.

Inferred:
1. A is lost, releases `aloneBy` and sleeps 10 ms. B polls every 20 ms. About half the time B wakes first and starts its worker. `workers.length===before+1` is still true.
2. B's worker (4127 MB on a 2048 MB grant) is ended at once. Its `terminate` never resolves in this fake, so B holds the slot for `goneBoundMilliseconds` = 200 ms (`pool:117`). The 150 ms check therefore passes too.
3. The test sends `done` to B's ended worker, which ignores it. A then starts a worker that nobody answers, and `await run` hangs.

Product fault: the header of the test ("a killed alone worker is replaced without blocking the pool") and its line 66 require that B stays behind A across the replacement.

Repair in `pool`:
- old: `const releaseSlot=()=>{if(ownsSlot){if(aloneBy===me)aloneBy=undefined;ownsSlot=false;release(slotState);}};`
  new: `const releaseSlot=()=>{if(ownsSlot){ownsSlot=false;release(slotState);}};`
- old (`pool:437`): `}}finally{releaseSlot();}`
  new: `}}finally{releaseSlot();if(aloneBy===me)aloneBy=undefined;}`

A waits for `active===0` while it owns `aloneBy`, and B holds nothing while it polls, so this cannot deadlock.

Make the test deterministic: `backoffMilliseconds:[10]` to `backoffMilliseconds:[60]`. Then B always polls during A's pause: red on today's code, green with the repair. One run of each settles the remaining doubt.

## ac697553 `🪤️grant-livelock`

Two cases are solved by `stale-grant-cases` (apply it; not redone here). Its expectations agree with my reading of the code.

Third case, not covered. Hand trace on today's code (ends in 2048, as in the log):
1. Start 2048, measured 3471, six growths denied, worker ended (`plan-grant`).
2. Readmission asks minimum 4339 (3471 × 1.25). The broker offers 2072, then 3600. Each refusal cuts one level, up to level 6, with the same ask.
3. `goAlone` (`pool:256`). A run-alone ask has no retry floor (`pool:297`, `alone===undefined?…:0`) and no measured minimum, so it is `{megabytes:4339, minimumMegabytes:2048}`. The broker grants 3600 and the load finishes with 2 workers.

The test's outcome holds. Only "last minimum ≥ 3019" fails. `🏃️slice-run-alone` (8/0) requires the opposite for a run-alone ask: its broker can give 3480 for a peak of 4127.

Repair:
- old: `expect(asks.at(-1)!.minimumMegabytes).toBeGreaterThanOrEqual(Math.ceil(3471*10000/11500));`
  new: `expect(asks[1]!.minimumMegabytes).toBeGreaterThanOrEqual(Math.ceil(3471*10000/11500));expect(asks.at(-1)).toEqual({megabytes:Math.ceil(3471*12500/10000),minimumMegabytes:elasticity.minimumMegabytes});`
- Title, old: `waits for the broker to give the full booking instead of failing`
  new: `is asked for again and, when the broker stays short, runs alone instead of failing`

What would change the verdict: a decision that a run-alone load must never start below its measured peak / 1.15. Then `🏃️slice-run-alone` is wrong too.

The five identical asks come from the fake, which throws a plain `Error`. The real gate says what it can give, and `cutDeeper` then shrinks the ask.

## 13e1636d `🪫️reservation-shrink`

Covered and live; not redone. One correction to `reds-resident.md`: 2327 is not a halved booking. Inferred trace: the grant is shrunk to 1536, the worker measures 1861 with growth off and is ended (`plan-grant`), and the retry asks ceil(1861 × 12500 / 10000) = 2327 as booking, minimum and floor (`pool:369`, `pool:297`). The patched line expects exactly that.

## 41a35690, "a growth that the gate cannot answer"

The "third ask 2048" is from `first-look-tests`. In `service-final` the ask passes and the case fails one step later: `overGrant` 0 instead of 1.

- Ask (product, fixed): the lapsed growth ended the worker without `unmetGrowth`, so `cutDeeper` (`pool:254`) did not remember 3500 MB. `regrow-books-need` added the flag (`pool:141`); the third ask is now 4375.
- Count (product, patch waiting): the lapsed branch at `pool:149` ends the worker without `counters.overGrant++`. The other two ways of ending an outgrown worker count it, and test line 197 expects it. `lapsed-growth-counts` adds it.

`regrow-at-the-last-cut` (also not live) moves the `unmetGrowth` handling; by reading, this case still asks 4375 with it.
