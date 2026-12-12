# CPG: capacity grant leaks (12/11 midday)

## Done
- Harness fix (item 2): `bunTestCeilingV1` (`🧰️framework/🔨️modules/🏃️process/🧪️testing/🟨️bun/🧯️ceiling/🟦️.ts`) returned no hook at all when the memory ceiling was lifted (`SEMIO_TEST_FILE_CEILING=off`, or a file whose ceiling is unlimited), so the orphan watch (reaps what a `bun test` run leaves running, e.g. `bun -e setInterval(()=>{},1000)` dummies, and the open-files stop) was lost together with the ceiling although it has its own switch (`SEMIO_TEST_ORPHAN_GUARD`). Now only the memory watch is skipped when lifted; the process watch stays unless `SEMIO_TEST_ORPHAN_GUARD=off`. Test updated in `🧯️ceiling/🧪️tests/🟦️.ts` (lifted ceiling keeps the process watch; both lifted -> no hook).
- Findings for items 1 and 3 (no code change, see below).

## Verified-by
- `repo test-file 🧰️framework/🔨️modules/🏃️process/🧪️testing/🟨️bun/🧯️ceiling/🧪️tests/🟦️.ts`: 7 pass, 0 fail.
- Live `repo capacity status` + `ps`.

## Findings
1. Two graph-plan grants on pid 12581 is NOT a leak or a double admission. pid 12581 is the resident graph service; every slice worker's grant is owned by the service pid. The slice pool runs up to `max(2,min(4,hostMB/8192))` concurrent slice loads. The two grants map to two live, busy slice workers (pids 45409, 76 min, 25 CPU-minutes, 3.0 GB RSS; and 30241, 31 min, 7 CPU-minutes); both state `R`. Each grant is released when its worker exits (`reserveGraphPlanCapacityV1` -> `release`).
   Why 7546 MB reserved vs 2.5/4.0 GB observed: the booking is the learned peak of the scope times 1.15, and `sliceShrinkKeepV1` (slice-pool `🧱️limit`) never lets the idle-watch shrink below the learned peak (design: a long quiet prelude would otherwise hand the memory back and make the owner phase wait to regrow). The idle watch (`reservationWatchV1`, below 50 percent for 60 s -> cut) is therefore disabled by that clamp while the learned peak is ~6.5 GB. The real cost is the 76 min single slice load, not the grant bookkeeping. Not changed: relaxing the clamp trades starved cargos for regrow waits of the owner phase; needs a decision (option: clamp to learned peak only for the first N minutes of a load, or cap the learned peak by the 8813 MB GMEM ask).
2. Dummy spawners: ~35 tests use `setInterval(()=>{},1000)` children; the exact `bun -e` form with the parent as spawner is in `resident.test.ts` (capture/channel), `routing/command/tests`, `run-record/tests` (line 47, plain `spawn` without tree kill), `termination/tests` (line 184), `watchdog/tests/owner/child.ts` (grandchild, by design killed by the owner watch), `capture/tests`. The warden claims 1024 MB (`unadmittedNeedMinimumMegabytes`) for any orphaned `bun-eval` root (parent launchd, no heavy ancestor any more), which is why a 30 MB idle dummy held 1 GB. Orphaning happens when the spawner dies before its teardown (killed run); the orphan watch is the reaper, and it was missing for lifted-ceiling runs (fixed). Not fixed: a killed repo wrapper still leaves its dummies (the watch lives in that wrapper); a warden rule "do not claim an idle orphan root (cpu share ~0 over the claim window) and drop its existing claim" is the systemic follow-up (needs `cpuSeconds` of the tree in `unadmittedWardenRootsV1` plus a release path out of `admitUnadmittedTreeV1`); written down, not implemented.
3. Quiet grants (pids 44411, 22863) belong to live `repo run` clients sleeping while the service works (a child is alive under 22863). 512 MB is about what they observe (218/449 MB). Releasing the grant entirely would leave a live 200-450 MB process untracked by the gate; leaving as is. They are long only because the run is long.

## Not done
- Warden idle-orphan claim rule (follow-up above); learned-peak shrink clamp relaxation (decision needed).

INSTALL REQUEST (CPG): none needed for tests (test-harness code runs from source via bun); the running warden/daemon is unchanged.
