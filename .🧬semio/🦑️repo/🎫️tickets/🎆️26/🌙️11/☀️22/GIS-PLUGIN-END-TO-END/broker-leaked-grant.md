# Broker leaked grant (2026-12-09 04:09)

## Finding
The native-build admission broker (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`, `startAdmissionBrokerV1`) books a grant by adding an `Entry` to its `running` set when a unit is admitted. The grant was released only by (a) the unit's `done` message, (b) the unit's socket closing (`forget`), or (c) the silence watchdog: no `rss` report for `runningSilenceMilliseconds` = 1,200,000 ms (20 min). The broker never looked at whether the holder (`request.pid`, the compiler wrapper) still existed.

## Root cause
When the wrapper's process died without its socket closing (an inherited/duplicated socket fd kept open by a surviving process, or a connection that never delivered EOF), neither (a) nor (b) fired. Path (c) is 20 minutes long and is reset by any report on that socket, so a booking of 4,281 MB (`xlsx_base`) stayed in `running`. The decision law (`admitWaitersV1`) subtracts all running bytes from the budget, so the five waiting wrappers were never admitted; the stall rescue only forces a unit when `running.size === 0`, so it could not help either. Deadlock at 1,967 units.

## Change
- `🟦️.ts`: new `processHolderV1(pid)` (start time token: Linux `/proc/<pid>/stat` field 22, other POSIX `ps -o stat=,lstart=`, Windows liveness only; `null` = gone or zombie, `undefined` = unreadable). The broker records the token in `Entry.holder` at admission (both admission sites) and `revokeGoneHolders` revokes any running grant whose current token is `null` or differs (pid reuse): removes it from `running`, gives back grown reservations, logs a bilingual line, destroys the socket. It runs at the start of `schedule()` while units wait (throttled) and on the periodic timer (`bounds.holderCheckMilliseconds`, 5000 ms). New option `holder` for injection. A holder unreadable at admission is never revoked (unverifiable pids stay safe, e.g. fake pids in tests).
- `🧬️schema/🔣️.json`: bound `holderCheckMilliseconds: 5000`, bilingual message `waits.gone`, description updated.
- `🧪️tests/🪦️holder/🟦️.ts` (new): reproduces a grant with a dead holder blocking the waiter (failed first: `processHolderV1` export missing / no revocation), pid reuse, unreadable holder, and real-process token checks.

## Tests (bun via `repo test-file`)
Red before the change. After: holder 2/2, watchdog 11/11, waits 10/10, growth 17/17, overhead-livelock 4/4, available/broker 26/26, listener 8/8, deadlines 10/10 pass. `🪆️parent` has one failure ("live parent reservation is authoritative in the actual inherited environment"), a host-capacity ledger test that does not touch broker code (not verified against baseline).

## Rollout
TypeScript only; no Rust change, no compile. The broker runs inside the repo tool, so it takes effect after the sealed repo snapshot is promoted (`SEMIO_REPO_SEAL=promote repo capacity status`) and for any broker process started afterwards (running brokers keep the old code). Not promoted by me.
