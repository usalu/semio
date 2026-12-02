# Graph-plan input pinning

Follows `graph-plan-throughput.md` (recommendation 1). Base path `B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`.

## Idea

The plan reads the build infrastructure (`B/` itself) as an input and keeps being moved by edits to it (50+ machines replicate edits into it). From now on the plan is pinned to the build-infra state it started with: a change of a file below `B/` during the plan is deferred to the next generation instead of re-entering a settle or repair round. The seal names those rows as later changes, so the next generation finds them stale and re-infers exactly their readers.

The pinned roots are derived from the module location (`planPinRootsV1(dirname(load/🟦️.ts), 2)` = the `🏗️build/` directory), not hard-coded.

## Changes

| Where | What |
|---|---|
| `B/🕸️graph/📥️load/📌️plan-pin/🟦️.ts` (new) | `createPlanPinV1(roots)`: `pinned(path)`; `hold(rows, probe)` gives a pinned row the verdict it first got in the plan (a row that held keeps holding, a refused one is probed again); `planPinRootsV1`; `planPinDeferredTextV1` (en/de line). |
| `B/🕸️graph/📥️load/📌️plan-pin/🧬️schema/🔣️.json` (new) | The en/de text of the `[graph-pin]` line. |
| `B/🕸️graph/📥️load/🔁️inventory-rounds/🟦️.ts:12,21,36-38` | New port `pinned`: a moved path of the pinned input is tolerated in the round that names it (and its owners are named volatile) instead of after `volatileRounds`/`inventoryRounds` rounds. Without the port nothing changes. |
| `B/👁️observation/🟨️.mjs:427-431,1391,1399,1407` (+ `🟨️.d.mts`) | `settleObservedComputationV1` takes `pinned`: a pinned path read in two states (between owners or inside one) is no contradiction, so the owner-phase settle rounds (`graph-settle settled:false`) follow every other path only. |
| `B/🕸️graph/📥️load/🟦️.ts:204` | One `pin` per plan (roots = the build dir). |
| `…/📥️load/🟦️.ts:268` | The owner memo check goes through `pin.hold`: pinned memo rows keep their first verdict within the plan, so an edit of build infra no longer re-observes the owners that read it. |
| `…/📥️load/🟦️.ts:281,314` | `pinned` handed to the owner-phase settle and to the inventory settle. |
| `…/📥️load/🟦️.ts:369-379` | The seal check partitions stale rows: pinned rows go to `deferred` (never to `stale`/`moved`, never evicted); `verify` re-checks exhaustively only when the first stale row was pinned, so non-pinned stale rows are never hidden behind a pinned one. |
| `…/📥️load/🟦️.ts:398-399` | When the only drift is pinned (deferred rows or pinned volatile inventory paths) the plan seals now (`[graph-pin]` line, en+de) instead of repairing again: so a plan costs at most one extra pass for pinned drift and `repairRounds` (4) for everything else. |
| `…/📥️load/🟦️.ts:408` | The seal verdict counts the deferred rows (`sealed-with-later-changes`, `laterChangedOwners`), so the next generation re-checks those owners. |

## Bounds (why the plan converges)

- Pinned drift: inventory tolerates each pinned path in the round that first names it (at most 1 + the number of distinct pinned files that moved, independent of how often they move), the owner-phase settle ignores it, the memo hold ignores it, the seal check defers it, the repair loop breaks on it. No pinned edit can start another round.
- Non-pinned changes: unchanged bounds (`repairRounds` 4, `inventoryRounds` 4, `inventoryVolatileRounds` 3).

## Tests (run with `repo test-file`)

- `B/🕸️graph/📥️load/📌️plan-pin/🧪️tests/🟦️.ts` (new):
  - pinned predicate versus `node:path` `relative` (independent oracle), including sibling-prefix and `..` paths;
  - `pin.hold`: verdict caching, refused rows probed again, unpinned rows probed every time;
  - simulation: a build-infra file moves every `period` in {1,2,3,5,8,13} attempts of a simulated clock; pinned plan seals in at most 1 + distinct moved pinned files rounds with only pinned paths volatile, and never needs more rounds than the unpinned run of the same world;
  - an outside path is still followed (3 attempts, nothing volatile);
  - a pinned path read in two states inside one owner: unpinned refuses after 4 rounds, pinned seals in 1 read; a non-pinned path with a pin elsewhere still refuses;
  - en/de line.
- Verified: `repo typecheck` passed (0 errors) for the touched `load`, `plan-pin`, `inventory-rounds` sources and for `👁️observation/🟨️.mjs` with its `.d.mts`.
- Run with `SEMIO_HOST_CAPACITY=off` (the gate was starving the run behind the `graph-plan` grant): `test-file: 6 passed, 0 failed` (`🗑️generated/pin-test-4.txt`): plan-pin 7, inventory-rounds 12, settle-churn 4, seal-under-churn 3, repair-rounds 32, settle-conflict 3.
- The first run failed one simulation claim of mine: a pinned plan does not always seal in 2 rounds, because a pinned path is tolerated only after it first moved, so a plan whose different build files move in different rounds needs one more round per new file. The test now asserts the real bound: rounds <= 1 + number of distinct pinned files that moved (finite, never driven by the edit rate), and never later than the unpinned plan.

## What is left

- 2. Per-owner publication of owner records: not done. `repositoryBuildGraphWriterDirectoryV1` (`📥️inputs/💾️storage/🟨️.mjs:228`) writes into a staging root while a plan is in flight (`stagings.getStore()`), and promotion happens at seal; publishing per owner means promoting a single record out of a staging that the seal still validates, which needs a design decision on the record's validity contract (rows citing build-infra files). With the pin the rows of those records are now stable for the plan, so the follow-up becomes safe to build.
- 3. Phase booking of the grant: not done. `reserveGraphPlanCapacityV1` already returns `grow`/`shrink`, and the slice pool shrinks (`🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs:119`, `look.keepMegabytes`); the log shows no `shrunk to` for the grant, so the pool's look does not fire between passes. Needs the pool policy owner. The cap itself (4000 bp of the host) is policy.
- Farm children (`pool.discover`, heavy child) read build-infra files with their own filesystem view: their rows enter the plan through `retainObservedRowsV1` and are covered by the row-level pin (conflicts, memo holds, seal), but their reads are not served from a snapshot. A snapshot port (`withObservedWorldV1`) over the build dir is the next step if rows can still be inconsistent inside one owner.
- Fleet-fetched owner records whose rows cite changed build-infra files are still rejected on arrival (`N stale so far`): only an in-plan hold is pinned.
- The service must be restarted once to run the new code (the long-running `graph-plan` process loaded the old modules).

## Audit follow-up (G1, G2, G5)

- G1: the simulation now asserts the exact round count from the move schedule. Oracle: a build file `at` first moves in round `r_at = (period - at mod period) mod period || period`; a moved file is tolerated, so the plan seals in the first round no untolerated file first moves in, `expected = min{r >= 1 : r not in {r_at}}`; it also asserts the number of moved files equals `|{r_at < expected}|` and `rounds <= 2 * inventoryRounds` (8, the hard cap of the loop), for every period 1..14 with 6 build files. The earlier claim `rounds <= 1 + moved.size` is gone. Finding: the worst case (period 6, all six files move in rounds 1..6) takes 7 rounds, above `repairRounds` (4) and `inventoryRounds` (4) but below the hard cap; the unpinned plan on the same world is refused (throws at the cap), so pinning is never worse. A stricter bound (tolerating the whole pinned subtree on its first move) would change what the membership hash covers and is not done.
- G2: the source-regex test in `inventory-rounds` (`the graph load asks the same bound ...`) is removed (it only matched text). The behaviour it stood for is covered by the two behavioural `followBoundV1` tests next to it (exact budget; model of the read loop) and by `seal-under-churn` and `repair-rounds`, which run the real load loop. Note: that test and `followBoundV1` come from a concurrent change in the same file, not from the pinning.
- G5: all 6 files were run through the normal capacity gate (`🗑️generated/pin-test-5.txt`): inventory-rounds 11, settle-churn 4, repair-rounds 32 and one more 4-test file passed; the plan-pin file in that run failed on the loose simulation (the unpinned run threw at the cap, the test did not allow it), fixed in the test; plan-pin then passed alone (`pin-test-6.txt`, `SEMIO_HOST_CAPACITY=off`, 7 tests). The gate again queued one file for 15+ minutes behind other grants; the plan-pin file has not yet passed through the gate after the fix.

## Part 3: the booking tracks the footprint (grant guard) and what the 6.5 GB is

### What happened at 10:23 (service log `host-863eb8d896b4.log`)

- The plan was admitted lean (2760 of 6553 MB), then asked to grow to 6633 MB and waited (`work has to run, waiting ... to grow the reservation`, 184 lines). The slice pool stops the worker while it waits, but `growth.waitMilliseconds` (90 s) abandons the wait; after a denied growth the pool resumed the worker and ran it on for `cooldownMilliseconds` (120 s) with no check against the grant, and with `growths >= maximum` or above the ceiling it never checked again. Only the plan limit (6553 MB) and the 60 % ceiling stood between 2263 MB booked and 6559 MB used. The gate therefore showed `-3613 MB spare`: the memory was resident and unbooked.
- The test that documented this ("after the declared wait the worker runs on") was the intended deadlock guard (two planners waiting for each other), not a feature.

### Fix (`🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs`)

- `judge` now ends a worker whose tree exceeds its grant by `sliceGrantGrowth.overGrantBasisPoints` (11500, new in the schema) when the grant cannot be grown (growth denied or expired, maximum used, above the ceiling) and the reservation can grow at all (a gate that books). The worker is terminated, which frees the memory the gate cannot see, and the load is admitted again with `observed x headroom` as its booking (`plan-grant`, up to `growth.maximum` re-admissions, then the error). No unbooked run, no deadlock: the memory is released instead of waited for. `counters.overGrant` counts it.
- The booking order stays: lean start, growth while the worker is stopped, and the learned peak (written when the worker ends) as the standing booking of the next admission.

### Tests

- `🏡️resident/🧪️tests/📈️grant-growth/🟦️.ts`: the deadlock test now asserts the worker is ended and admitted again with a booking of at least `3500 x headroom`; a worker that cannot be grown is ended at once and never resumed; a rising footprint ends with `plan-grant` after the declared maximum, with a bounded number of asks.

### What the 6.5 GB is (from the log, no new harness run: a full plan needs the very capacity under dispute)

- Resident 6.7 GB = heap 4.0 GB + external 0.2 GB + about 2.5 GB the allocator holds (`slice-release`: resident 6700, heap 3962, external 184).
- Heap census at 4 to 6.4 GB: 12 to 25 M objects, strings 5 to 13 M (about half), Object 2 to 7 M, Array 1.4 to 2.6 M, WeakRef 0.4 to 0.5 M (string interning). It grows with the owners inferred (4.0 GB at about 100 owners, 6.4 GB at 520).
- The owners that dominate are the heavy ones, inferred in the parent because the 4096 MB child does not fit (`graph-owner-heavy ... leaves no room for a child of 4096 MB`): `framework-os-dev` 287k prior rows, `dsl-derive-rs` 227k, `s-dev-composition` 216k, `workspace` 70k to 264k, each re-read per pass.
- Not changed: streaming of the 200k observations and the memo verification (`holdChunkRows` already chunks the verification; `captured.observations` and the owner rows stay resident until the seal), and the heavy-owner child fit. Both need a design: the plan has to book the child (4096 MB) from the same grant instead of competing with it, and the sealed rows have to move to a page file like `ownerFactsPagesV1`. This change makes the cost visible and bounded (the plan can no longer hold memory the gate does not know); it does not make the plan smaller.

### Verification of part 3

- `repo test-file` (with `SEMIO_HOST_CAPACITY=off` for admission, because the gate was starved by the `graph-plan` grant again; the pool tests are hermetic and now `delete process.env.SEMIO_HOST_CAPACITY` themselves, so the grant guard is on inside them): grant-growth (new and rewritten tests) and plan-limit 2 files passed; plan-guard, cut-load, cut-stops, booking, reservation, restart, slice-coalesce, pass-notice, host, history passed (10 of 12 in the first run; the two failing ones, reservation-shrink and claim-refresh, depended on the caller's `off` and pass with the same hermetic line: `pool-test-8.txt`).
- `repo typecheck` on the slice pool and its test timed out after 600 s on the fleet (32 files): not verified.
- Not verified: a real plan under the new guard (needs the restarted service). Expect `graph-plan` to be admitted lean, to grow while stopped, and, when the gate does not answer, to be ended and re-admitted at its observed footprint x 1.25 instead of running on unbooked.

### Regression fix: an over-grant plan waits, it is never failed (service restarted 10:50)

`repo run @semio-tech/process-js:test` failed with `plan-grant` after about 250 s: the re-admissions were capped at `growth.maximum` and the error thrown after the cap. A plan that needs more memory must wait, not fail.

- `slice-pool/🟨️.mjs`: the cap on re-admissions is removed. The over-grant guard fires only while a bigger booking is possible (`granted < bookable`, with `bookable = min(slice ceiling, host - floor)`); a re-admission books `observed x headroom` (at least the footprint) and asks the gate for all of it, so it waits in the capacity queue with progress like any request. Each re-admission books strictly more than the one before, so the loop ends at the ceiling at the latest.
- At the ceiling the guard stops and the existing plan guard answers: a plan above everything the host can book gets its typed, bilingual refusal (`plan-memory`, `host-graph-plan-*` lines), never `plan-grant`. A need above total minus floor is therefore the only refusal.
- Tests (`📈️grant-growth/🟦️.ts`): the plan that outgrows its grant is ended and re-admitted at a booking of at least its footprint x headroom with `minimumMegabytes` equal to the full booking (it queues for all of it) and then completes; a footprint above the booking ceiling ends with a typed refusal other than `plan-grant` and a bounded number of asks. The two earlier tests that asserted the cap are gone (that assertion was the bug).
- Run (`SEMIO_HOST_CAPACITY=off` for admission; the pool tests delete it themselves): grant-growth and plan-limit 2 of 2; plan-guard, reservation-shrink, cut-load, cut-stops, booking, reservation, claim-refresh, restart, slice-coalesce, pass-notice, host, history 12 of 12 (`pool-test-15.txt`, `pool-test-16.txt`).
