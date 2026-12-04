# Note final: what the compiler broker waited for (build 36, 2026-12-04 13:30)

## Findings

Two separate brokers, one per build process (`semio-broker-<pid>-*.sock` under `.cache/b/r/m/nx/tmp`): pid 32101 (repo cli build, unit `repo`) and pid 40141 (note component build, unit `semio_hub_note_component`). They share no door; they only compete for host memory and for the host-wide unit-cache compile slots (`.cache/b/r/m/u/s`, `q`, `k`).

1. **Waiter 1, `semio_hub_note_component` (wrapper pid 44413), first 15 min: unit-cache slot hold-and-wait, not the broker.** Slots = 2. Slot 0 was held by the repo unit wrapper (pid 51103, waiting for its own broker), slot 1 plus the `alone` guard (`k/alone.lock`) by 44413, which needs every slot (`acquireAloneV1`, bound `aloneMaximumWaitMilliseconds` = 15 min). It ended by itself at 15 min ("compiled without being alone"), then went on to its broker (40141): growth wait (grant 3921 -> 6662 MB came), then queued.
2. **Both units now wait on one thing: the broker's own free-memory measure.**
   - note unit: `needs about 6144 MB, budget 2051 MB, grant 6662 MB`, "waits in the broker queue although nothing runs". It is `requirePhysicalRoom` (managed non-host cdylib), so even forced it is admitted (`waited-out`) only when `availableBytes >= predictedBytes` (6144 MB).
   - repo unit: strict native final, needs `4096 + 15 % margin (2458)` = 6554 MB of available memory (strict finals are never waited out).
   - The broker reads `hostAvailableBytesV1` = vm_stat kernel-available only (free + max(inactive+speculative, file-backed+purgeable)) = about 4475 MB now. The capacity gate and the warden use `reduceHostSampleV1`, which adds 50 % of the compressor's physical pages while the pressure is normal (`compressedReclaimBasisPoints` 5000): about 6800 MB now, what `repo capacity status` prints. So the gate said "7-8 GB available" while the broker waited for 6144/6554 MB against 4475 MB for over an hour. Yes: the broker ignored what the warden counts as available (the compressor share; inactive and purgeable were already counted).
3. **Estimate 6144 vs 4814 vs 6047** (all explained, no code defect):
   - 4814 MB = measured peak (`units.jsonl`).
   - 5535 MB = 1.15 x measured peak (`ownRows`, works: verified with a broker probe on the real history file); component-jobs adds the 512 MB controller = 6047 MB.
   - 6144 MB = broker estimate after a recent warden cancellation of this very unit: `max(predicted, 1.25 x cancelled megabytes)` (`cancelledFactorBasisPoints` 12500, window 1 h). It is a deliberate safety factor, but component-jobs does not apply it, hence the two numbers. Not changed here.
4. **No door deadlock between the two waiters.** They are in different brokers. The door (forced entry holds, no backfill, FIFO) is per broker with one waiter each. The cross-build coupling is only the slot hold-and-wait of point 1, bounded by 15 min.

## Fix

`createHostAvailableBytesV1` (the one synchronous reader behind the broker, the telemetry and every admission decision) now reduces the darwin counters with the same `reduceHostSampleV1` as the capacity gate and the warden (same policy `buildPolicy.hostCapacity`, kernel pressure level read through `sysctl kern.memorystatus_vm_pressure_level`, new ports `pressure` and `policy`). One function, one number on darwin; Linux (`MemAvailable`) and Windows are unchanged (no compressor counter there).

Files:
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🔋️available/🟦️.ts` and `🔣️.json` (hand-written per-row `reclaimedMegabytes`, independent Python kernel parser, raised pressure adds nothing, reader equals the gate sample on every fixture row)

## Does build 36 proceed on its own?

No policy reload exists: the brokers (pids 32101, 40141) run the old `hostAvailableBytesV1` in memory. They proceed only if the kernel-available figure by itself rises to 6144 MB (note) or 6554 MB (repo unit), now 4475 MB; the Claude desktop `git` processes freeing about 2 GB would do it, nothing else will. Restart build 36 (and the repo cli build, pid 32101 tree) to pick up the fix; after the restart the broker sees about 6800 MB and admits the note final (needs 6144 MB, forced and warden calm) at once.

## Residual risk (not fixed)

A unit that holds a unit-cache slot while waiting at its broker blocks an `alone` unit for up to 15 min (bound `aloneMaximumWaitMilliseconds`); the alone wait ends by itself. A structural fix would make the alone acquirer ignore slots whose holder has no compiler child, or lower that bound; not done here.
