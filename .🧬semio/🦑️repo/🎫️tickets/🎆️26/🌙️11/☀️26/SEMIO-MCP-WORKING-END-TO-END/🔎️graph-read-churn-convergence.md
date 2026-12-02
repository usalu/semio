# Graph Read Churn Convergence (Read-Only Audit)

Scope: read-only. No source files changed, no git write commands, no builds, no `repo dashboard`.
Log: `🗑️generated/gw-component-build10.txt` (about 2975 lines). The file interleaves at least two progress streams, so the seconds clocks below are approximate. Line numbers refer to that file.
Code root: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` (abbreviated `BUILD/` below).

## 1. Convergence rule

A read has two nested loops. Both are in the production path, not only in tests.

**Inner owner loop** (`BUILD/🕸️graph/📥️load/🟦️.ts`, one attempt of `loadBuildGraphOnceV1`):
- L358: `createPassReuseV1` is created per attempt. L370: `rounds` starts from `reuse.carried.round`, which comes only from the worker-recycle environment, not from the registry loop.
- L380-417: `for(;;)`. Each iteration is one owner pass followed by an inventory check (L401).
- L407: break and seal when `holds && !membershipMoved && !admissionMoved`.
- L409: break and seal when only pinned build-plan paths drifted.
- L411-413: throws `staleSourceFactsErrorV1` if the same stale signature repeats after one refresh. This is a throw, not a bound.
- L415: `followBoundV1({round: rounds, limit: GRAPH_LIMITS_V1.repairRounds, sealable: true})`. The bound is 4 (`BUILD/🕸️graph/🧬️schema/🔣️.json` L15). At `rounds >= 4` it returns "seal" and the loop breaks. Below 4 it follows (L416, `followed()` at L379 does `rounds++`).
- L383-396 (failure path): L389 `followBoundV1({..., sealable: captured!==undefined})`. "fail" rethrows (L390). "seal" seals the last captured snapshot (L391-395). Only a read that never completed a pass can fail at the bound.
- Net effect: at most 5 passes per attempt. The pass that ends at `rounds=4` seals. The sealed graph records the owners changed after the snapshot via `sealVerdictV1` (L418-419, `laterChangedOwners`, `sealStalePaths` = 4096), and the next read re-observes them.

**Inventory settle** (`BUILD/🕸️graph/📥️load/🔁️inventory-rounds/🟦️.ts` L24-50; called from `load/🟦️.ts` L310-337):
- Limits (L315): repairRounds 4, volatileRounds 3, inventoryRounds 4, lenient true.
- L40: once `streak >= 3` (the same dirty owners stay dirty) or `round >= 4`, every moved path becomes volatile and is tolerated by later attempts (the inventory seals with them named).
- L34: after round 8 (`2*inventoryRounds`) a failure throws, unless the attempt is lenient with a membership change. L45 turns lenient on at round 8. L33 throws a membership error raised by a lenient attempt, so that case fails rather than seals (see section 3).
- `orNothing` returns `undefined` instead of throwing (L34), and the owner loop then treats the membership as moved (L401 and L404).
- Pause per round: `Math.min(round,8) * 250` ms (load L325). `followBoundV1` (L55-57) is the same rule as the owner loop: follow below the limit, seal if sealable, else fail.

**Outer registry loop** (`BUILD/🕸️graph/📥️load/🧭️registry-follow/🟦️.ts` L92-122, `settleOwnerRegistryV1`, called from `load/🟦️.ts` L450):
- L95: `for(let round=0;;round++)`. Each iteration reruns the whole load attempt, including the inventory and the owner loop (L448-450).
- Stop conditions: no roots or abort (L102), no move and no adoption (L116), or `stalled > repairRounds` (L116).
- L115: `stalled = adopted ? 0 : stalled+1`. An adopting round resets the stall counter, so adopting rounds are unbounded. The comment at L91 says so explicitly: "only a round that added no row counts against the repair budget, so peers adding crates by hand never exhaust it".

**Quiet period** (`BUILD/🕸️graph/📥️load/🔕️settle-quiet/🟦️.ts` L19-23; `load/🟦️.ts` L286): a quiet wait before each re-pass, bounded by the policy's maximum. It delays passes but does not stop them. It is not a stop rule.

**Answer to Q1:** a read seals despite churn through the round bound (4 follow-ups per attempt), not through a settle window or a quiet period. At the bound it seals with the changed owners recorded as stale or later-changed. It fails only when no pass ever completed. It can keep going only in the outer registry loop, while each round adds owner rows.

## 2. The log: rounds, passes, durations

The "owners round" label is `rounds+1`. The boundary notice `round R` is `rounds` at the start of the pass, so notice R corresponds to owners round R+1 and to `taken (pass R+1)`. The notice fields come from `BUILD/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/👷️worker.ts` L55: `used`=round, `budget`=owners forgotten, `kind`=paths moved, `limit`=heap MB.

Current generation (starts at about line 2025, clock reaches about 1722 s at the end, roughly 29 min):

| Boundary notice (line) | Round R | Paths moved | Owners forgotten | Live heap |
|---|---|---|---|---|
| 2025 | 1 | 86 | 16 | 3077 MB |
| 2630 | 2 | 1 | 1 | 3639 MB |
| 2835 (repeats every tick to the end) | 3 | 1 | 2 | 3755 MB |

Taken counter per pass (ledger of 1413 owners):

| Pass | Start clock | Taken reached | Notes |
|---|---|---|---|
| 2 | about 625 s | 1412 of 1413 by 633 s | done in about 10 s |
| 3 | 1051 s | 1410 of 1413 by about 1117 s | about 66 s |
| 4 (current) | 1437 s | 1412 of 1413 by 1686 s | more than 250 s, still one owner outstanding |

Owners-round progress lines (denominator 3600, a different ledger from the 1413 taken ledger):
- round 2: clock 286 to 659 s, 7 to 377 of 3600
- round 3: clock 1041 to 1141 s, 0 to 95 of 3600
- round 4: clock 1431 to 1722 s, 8 to 294 of 3600 (log end)

Inventory attempts in the current generation: attempt 1 (97 lines), attempt 2 (190), attempt 3 (144). Each owner pass runs a full inventory walk (L401), which is the main per-pass cost.

Other context: the outer `[repo]` line reads "still working after 5411 s; last phase started: door.script". The log has zero lines matching "registry", "volatile", "seal", "recycl", or "restart". So no registry restart and no volatile seal has been reported in this generation.

**Converging?** Not monotonically. Forgotten owners go 16, 1, 2. Paths moved go 86, 1, 1, 1. One path changes on every pass, and it touches one or two owners. That is a near-fixed point, not a decay to zero.

**Will the current read finish?** Yes, by the code's bound. The pass that is running now is round label 4 (`rounds=3`). If it does not break at L407 or L409, L415 follows once more (`3 < 4`). The next pass (label 5, `taken (pass 5)`) ends at `rounds=4`, and L415 then seals. The read ends after at most one more pass plus its inventory walk. The exceptions are a throw at L388, L390, or L413, or an owner-registry invalidation (L364, L398), which restarts the whole read from the outer loop with the round counter reset. Neither exception appears in the log so far.

## 3. Is the read guaranteed to finish under constant churn?

Not as a whole. Layer by layer:
- **Owner loop:** bounded (at most 5 passes per attempt), but the bound is per attempt. Throws at L388, L390, and L413 bypass it.
- **Inventory settle:** bounded (volatile seal from round 4, lenient from round 8). Risk: L33 throws a membership error raised by a lenient attempt, so that case fails rather than seals. Not verified by a test in this audit.
- **Outer registry loop:** not guaranteed. In a 50-machine tree where peers keep adding owner rows, each adopting round resets `stalled` (L115), and each iteration reruns the whole read with `rounds` restarted (L358, L370). The read can repeat indefinitely, and each repeat grants up to 5 more owner passes.

Tests: the names in `BUILD/🧪️tests/🕸️graph/🌊️seal-under-churn/🟦️.ts` (L98, L120) and `🩹️repair-rounds/🟦️.ts` (L181 "repair rounds are bounded and the read then seals", L198) cover the owner-loop bound. `BUILD/🕸️graph/📥️load/🔁️inventory-rounds/🧪️tests/🟦️.ts` (L136, L151, L155) covers the inventory bound, partly as a model. The registry tests (`BUILD/🧪️tests/🕸️graph/🧭️registry-follow/🟦️.ts` L29-60) cover single and few-round retries, not a churn that adopts rows every round. I did not run any test.

## 4. Minimal clean design change

Option A (recommended, close to the request): snapshot semantics.
1. Seal on the revision captured by the first completed pass (`captured`, L405-406). Set `followBoundV1` so that a sealable read seals immediately, or set `repairRounds` to 1. Later changes go into `laterChangedOwners` (already in the verdict) and the existing forgotten-paths file and `sealStalePaths` make the next read re-observe them. Churn then costs at most one extra pass.
2. Make the registry loop share one round budget across adopting and non-adopting rounds. Carry the counter in `RegistryCarryV1` (L82) so each attempt continues it instead of restarting at 0. At the budget, refuse as now, or, if a graph exists, seal the remaining roots as stale.
3. Count the failure-path throws (L388, L390, L413) against the same budget.
4. Add a registry-follow test in which every round adopts a row, asserting termination within the budget.

Option B (existing partial design): bounded repair rounds followed by a seal with the remaining owners named and re-read lazily. This is what the owner loop already does at L415. Only the registry loop and the restart-reset need to change to make it guaranteed.

## 5. Summary

1. Convergence rule: the owner loop seals at the round bound (`repairRounds` = 4, L415 and L389), with later changes recorded as stale. Inventory bounds are volatile at round 4 or streak 3, lenient at round 8. The registry loop is unbounded while rows are adopted (registry-follow L115).
2. Log: 4 owner-round labels and 3 boundary notices in the current generation (paths moved 86, 1, 1; owners forgotten 16, 1, 2). Pass 3 took about 66 s, pass 4 has taken more than 250 s with 1412 of 1413 owners done. Not monotone.
3. Current read: it will converge. Pass 4 is followed by at most one pass (label 5), then the bound seals, unless a throw or a registry restart happens.
4. Guarantee: no under constant churn. The owner and inventory loops are bounded per attempt, but the registry loop is not, and a restart resets the owner budget.
5. Minimal fix: seal at the snapshot of the first completed pass, and share one round budget across the registry loop and its attempts, with a churn test for that loop.
