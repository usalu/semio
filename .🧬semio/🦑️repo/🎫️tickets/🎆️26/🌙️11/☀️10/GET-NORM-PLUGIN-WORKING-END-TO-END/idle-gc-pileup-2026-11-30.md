# Idle cache collector pile-up (2026-11-30)

## Symptom
On a 16 GiB host seven `repo cache gc --idle` processes (all ppid 1, 1 to 3 h old) were alive. Six waited at the machine capacity gate ("wants 1 job(s), 708 MB"), one ran. The waiters held queue places and memory forecasts that real builds needed.

## Root cause
1. **Spawner without single-flight across processes.** `runIdleCompactionChildV1` (`cache-gc/idle/loop`) is run by the maintenance loop of every sidecar with role `agent` (every worker) and `cache`. The loop only prevents overlap inside one sidecar; N sidecars (and restarts, which leave orphans behind) each spawn their own collector. The disk-watermark controller (`compactArguments` = `cache gc --idle`) is a second spawner with only a per-warden lease.
2. **The idle command was admitted like any `cache gc`.** `cache` + `gc` is in the admission table with operation `command`, so `admitBuildCapacityV1` queued it in the fair FIFO of the gate. Idle work that waits is not idle: it held a queue place for hours.
3. **No machine-wide instance check** in the command, so every queued duplicate would eventually run one after another.

## Fix
- `cache-gc/idle/single` (new): machine lease of the idle collector in `<host-capacity directory>/idle-gc/holder.json` (the per-user directory every checkout shares). The record is pid plus creation time, written whole and atomically (hard link), judged with `processHolderAliveV1`, the same pid plus start-time liveness the lane pool uses; a dead or reused holder, a corrupt record or one without creation time is replaced. `tryAcquireIdleCollectorV1` refuses at once, `liveIdleCollectorV1` is the read-only check, `idleCollectorInvocationV1` recognises `cache gc --idle`.
- Gate: new option `immediate` on `withHostCapacityV1`. A request that is not admitted at once (any wait verdict, or a hold of the warden) removes its waiter and throws a refusal with code `not-admitted-at-once` (`hostCapacityNotAdmittedV1`; message `notAdmittedAtOnce` in English and German). `admitBuildCapacityV1` accepts and forwards `immediate`.
- `runOwnedBuildInvocationV1`: for `cache gc --idle` it first takes the lease (exits with a short bilingual note when another idle gc lives, running or waiting), then runs under `immediate`; a refusal is printed as a note and the command exits 0 so a later idle moment retries. The lease is released in `finally`. The explicit `repo cache gc` is untouched and still waits.
- Spawners: `runIdleCompactionChildV1` spawns nothing while a live idle collector exists; the disk-watermark controller got a port `idleCollectorAlive` (real port reads the same lease) and skips starting a `compact` reclaim while one runs. `graphCollectorEnvironmentV1` now keeps `SEMIO_HOST_CAPACITY_DIRECTORY` so the child and its spawner agree on the lease directory.

## Tests
- `cache-gc/idle/single/tests`: JSON corpus (lease cases and recognised invocations) checked against an independent Python oracle; lease on a real directory (refuse while alive, takeover after release or death, release removes only own record, reused pid is not a holder, twelve simultaneous starters leave one holder).
- Gate test: an `immediate` request is admitted when there is room; on a full machine it refuses quickly in English and German, never queues, leaves the holder alone.
- Disk-watermark test: no `compact` scope starts while `idleCollectorAlive` is true, it does when false.
- Loop test: the real pass spawns nothing while another idle collector lives.

## Verification status
- A first `repo test-file` run of the new single-instance test file failed only because of a wrong JSON import path (`../` instead of `./`); that is fixed.
- The combined run of all four test files (single, loop, disk-watermark, gate) never got past the capacity gate: the request waited over 65 minutes behind other sessions' 2600 to 3400 MB commands on the saturated host (a "head that cannot be admitted" situation, see `capacity-unachievable-head.md`) and was cancelled. The new and changed tests have therefore NOT been run to a green result yet. Re-run when the gate is free:
  `repo test-file <single>/🧪️tests/🟦️.ts <loop>/🧪️tests/🟦️.ts <disk-watermark>/🧪️tests/🟦️.ts <gate>/🧪️tests/🚪️gate/🟦️.ts`.
- Other `cache gc --idle` waiters ("wants 1 job(s), 708 MB") were still listed by `repo capacity status` when this was written: they were started by sidecars that still run the old code and leave once those restart on the new code (not killed here).
