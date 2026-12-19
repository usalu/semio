# Waiter behind a silent dependency-store holder

## Root cause
- `acquireConcurrentLeaseV1` (concurrent/💾️storage) only probed, reported `waiting` and called `reclaim` (an `observeLeaseHolderV1` yield request) for an exclusive holder. It never acted on how silent the holder was; the limit is the 6 h `maximumQueueWaitMilliseconds`.
- The registry look (`observeDependencyStoreHoldersV1`) only drops holders whose pid is gone or reused (start time) or whose start is unreadable and heartbeat is older than 300 s. A live holder with a matching start stays "present" however long it is silent (by design, for ancestors).
- The reclaim path default is `request` mode: a yield request is written, but the holder honours it from its own event loop. A blocked or lagging holder (g1-server load ~100, `silentMs` 348 s) never reads it. `terminate` mode was off, and the standing-based `stuck` judgement counts CPU and children as progress, so it never fired.
- The holder's own lock bound (`boundConcurrentLockV1`, 30 min / 10 min no progress) runs inside the holder's event loop, so it cannot fire when that loop is blocked.

## Change
- Schema (`concurrent/🧬️schema/🔣️.json`, `wait`): `holderSilentMilliseconds` 900000, `holderNoProgressMilliseconds` 900000, `holderStuckWaitMilliseconds` 600000. New event `holder-stuck`; texts `holder-stuck` and `holderStuck` in EN and DE.
- `concurrentHolderVerdictV1` (concurrent/🟦️.ts), pure:
  - `silent`: registration silent for at least 900 s.
  - `no-progress`: registration silent for at least 300 s and progress silent for at least 900 s.
  - Otherwise null: a holder that keeps renewing and progressing keeps the long limit.
- Waiter (concurrent/💾️storage): on a verdict it reports `holder-stuck` once per holder and, for an exclusive holder, calls `reclaim(..., stuck=true)` every progress round. If the holder is still there after `holderStuckWaitMilliseconds` (600 s, instead of up to 21600 s) it throws a bilingual `holderStuck` refusal that tells the user to stop the process. Once the holder is stopped, the next probe acquires the lease.
- `observeLeaseHolderV1` (leases/📈️standing/🤝️yield) takes `proven`. It raises mode `request` to `terminate` unless `SEMIO_LEASE_RECLAIM=report`, and treats the holder as stuck. The existing guards are unchanged: a request older than the 120 s grace, no progress since the request, OS start time equal to the registered start, same user (signalable), SIGTERM then SIGKILL of the verified tree, and a `reclaim.jsonl` log.
- Gone or reused pids were already handled (`holder-gone`, registry entry removed).
- The report line carries `progress` (seconds without progress).

## Tests (all run with the repo bun)
- New `concurrent/🧪️tests/holder-stuck.json` and `holder-stuck.test.ts`. 11 JSON vectors checked against an independent Python oracle, with the fixture bound tied to the schema. Virtual-time waiter laws:
  - reclaimed holder: the wait ends;
  - unreclaimable holder: bilingual refusal at about 600 s;
  - renewing holder: waits to the long limit with no proof;
  - EN/DE placeholder parity.
  - Result: 5 pass.
- `leases/📈️standing/🧪️tests/🟦️.ts`: new law for `proven` (default request mode becomes SIGTERM; `report` blocks it; a changed identity blocks it; no proof means no signal). Whole file: 29 pass.
- `concurrent/🧪️tests/🟦️.ts`, `lock-bound.test.ts`, `restamp.test.ts`: all pass. The "readers are never blocked" test needs `--timeout 60000` on a cold or loaded host (it spawns a bun child and hit the 5 s default); with that flag all 21 tests pass.

## Not changed
- The sibling wait `retryWhileDependencyStoreBusyV1` (funding module) and the ready stage rule `stage-holder-silent` (300 s) still use the old behaviour. They could reuse the same verdict as a follow-up.
- Not verified on g1-server. The exact reason the holder stayed `silent` but not `stuck` there is inferred from the code.
