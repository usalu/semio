ready to land: /Users/ueli/semio-wave-sp/1204/WC1/stage

# WC1 (12/04 23:30): why "1 of 15 workers compatible", and the fix

## Finding (Q1)
- "Compatible" is `placementCompatibleV1` (`🗓️scheduler/⚖️placement/🟦️.ts`): not tried, not the requester, and `remoteExecutionPlatformMatchesV1(required, worker.properties)`. It is no seal, digest, freshness or implementation comparison.
- The `required` list of a **pinned** attempt contains `semio-pin=<origin>`, which only that machine offers. So every pinned attempt counts exactly 1 compatible worker (0 when the pinned origin has no registered worker, as `pinned to g1-m10`) by construction. It is not a mismatch of toolchain, platform or seal.
- The pin comes from the gate fallback of `offloadCheckoutTestV1`: the unpinned try runs first, and when it ends in `worker-policy` / `queue-timeout` / `no-compatible-worker` the client pins `peers` one at a time. The final decline is the LAST pinned attempt. PN1 already found this (random pins) and ranks them (PN1c, queued). Not a leftover pin; it is that fallback.
- Unpinned declines of the same land show the true figure: `17 workers, 14 compatible, 1 with headroom` (B115344). So 13-14 of 16-17 workers are compatible (only the asker, linux g1-m04 and windows g1-m05 are not). The real blocker is room: memory (`cargo needs 6144 MB, only 274 MB are free above the floor`, warden guard).
- Two things hid this: the count line described one pin, and the per-worker reasons listed only the first 2 platform-compatible workers (the pinned one), then the client cut the whole detail at 300 characters (the `…the machine swaps )` cut in B174648).
- The typecheck line of B174648 is a different cause: `this machine is not Ready (Incomplete fleet observation)`, so no peers at all. Not touched here.

## Fix (staged)
- New `⚖️placement/🗣️standing/🟦️.ts`: `placementStandingV1` gives, for every worker, a state and a bilingual reason (`tried`, `requester`, `platform` with the first lacking property and what the worker offers, `draining`, `slots`, `cooling`, gate `need` text, `silent`, `pressure`, `headroom`, `memory`), plus counts with the pin left out (`compatible`, `headroom`, `fit`), the `pin`, and an `absent` row for a pinned origin without a worker. `placementStandingTextV1` names workers with the same reason together, cut at 1400 characters with a count.
- `🗓️scheduler`: the decline counting uses it (`15 workers, 14 compatible (pinned to g1-m02), 5 with headroom`), and `declinedWhy` lists every worker instead of two. Unpinned counts are unchanged (same numbers as `placementIdleCountV1`), the existing test strings still hold.
- `🚀️offload/🔬️checkout-test`: schema `limits.maximumDetailCharacters` 2400 (was a literal 300) read by the client, so the reasons reach the land log.
- The decision predicates (`placementCompatibleV1`, `placementHasHeadroomV1`) are unchanged: a pin must still restrict placement. Only what is counted and shown changed.
- Live-site wiring: scheduler line of the decline (submission check), `declinedWhy`, and the client detail cap are the real call sites.

## Proof
- Overlay `~/.l/3f08/boot-WC1` at nice 15 with `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, deleted afterwards.
- Fails before: the new scheduler test against the live scheduler gets `(4 workers, 1 compatible (pinned to two), 0 with headroom); two: no report of the need` (the evidence shape); passes with the stage.
- Oracles: `🗣️standing/🧪️tests/🐍️.py` (independent Python derivation of states, platform gaps, counts, pin on 600 random fleets), plus property tests that the unpinned counts equal `placementIdleCountV1` and that `open` is exactly compatible-and-headroom.
- Tests: 6 new/touched placement and scheduler files (59 pass, 1 skip, 0 fail): placement, standing (new), scheduler tests (incl. cooldown, free-in, counters), need-admission, checkout-test tests, scheduler dispatch.
- Stage-restricted tsc (60 files): 0 errors in the touched production files; the only error in new files is the missing bun types of the ad-hoc tsconfig (same as other tests).

## Queue and dependencies
- `WC1 /Users/ueli/semio-wave-sp/1204/WC1/stage` as 3rd line of the queue, no afters. Precheck: OK.
- PN1c touches the same scheduler, placement and client files. I added my import on a separate line and only touched lines PN1c does not: `git merge-file` of PN1c's trees onto my stage merges cleanly, both orders land.
- Leftover for after PN1c lands: three imports in `🗓️scheduler/🟦️.ts` (`placementCompatibleV1`, `placementNeedWhyV1`, `placementRequiredV1`) are now unused; they sit on the line PN1c edits, so removing them now would conflict.
