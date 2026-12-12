# Lane REP (12/11 Midday): replica backlog and catch-up

## Measured (store, 13:00 local; script rep-backlog.ts)
- Estimated events behind (segments x capacity) are 5-7 M for m02, m04, m08, m10, m11, m12, m13, m15, m16, m17, m18, m19 (g1-server alone 3.5-4.6 M), 0.1-0.2 M for m01, m06, m14. Real queue (`queue.incoming`): m05 994k, m11 783k, m08 599k, m10 458k, m02 441k, m06 399k, m12 343k, m01 306k, m16 283k, m15 204k, m18 149k, m17 59k (draining, 120 events/s, 5402 in 45 s).
- Apply samples are 0 and queue and cursors do not move over 45 s on m02, m08, m10, m11, m12, m14, m15, m16, m18: all of them are RETIRED (retired.json by g1-server: m02, m08, m10, m11, m12, m14, m15, m16, m18). phase.json shows `loop:pause`.
- m01 (apply:materialise, 6 h old record), m06 (publish:outbound, 7 turns, 6 h old), m04/m13/m19 (attest 2.5-5.7 days old) are not retired but silent.

## Cause
A retired daemon skipped its whole turn (TS `🔁️replica/🟦️.ts` retirement branch, Rust `🏃️daemon/🦀️.rs` `working = ... && !retired`): no publish (intended) but also no follow/apply. Retirement was meant to stop stale publishing from a half-applied tree, yet it froze that tree for good, so the worker keeps a torn tree (new engine file, old tiers/faults files), cannot ever catch up and, because its attest said `sync:false`, the readiness bound (`readyReplicaBacklogV1`, needs `sync:true`) did not even wait: stages built on the torn tree (m11 compile errors, missing `🚪️shims/🟨️.mjs`).
Second contributor: apply order is oldest hlc first and cursors move only after the queue drains, so a draining worker (m17) is torn in between by design; the readiness wait covers it only at >= 2000 queued.

## Fix
- TS: retired branch now runs `followOnceV1` (apply only, no publish); attest `sync` no longer drops to false when retired (a following replica is catching up, so readiness waits). Test `a retired daemon reports one retired event, publishes nothing but keeps applying ...` (updated, 🧪️tests/🟦️.ts).
- Rust: `follow_slice` extracted from the daemon turn and used by both the working and the retired turn; test `a_retired_daemon_keeps_applying_what_the_fleet_publishes_and_publishes_nothing`.
- Needs install (daemon code on every worker + native). Retired workers then converge without undo.

## Drain gate (coordinator decision, 12/11 13:35)
- `readyReplicaBacklogV1` (ready sidecar TS, `🛰️sidecar/🚦️ready/🟦️.ts`) now returns the queue size whenever `queue.incoming > 0` (fresh attestation, sync true); `replicaBacklogEvents` (2000) stays in the schema only as the "large backlog" information level. The attest of a retired, following replica keeps `sync:true`, so it gates too. The gate has no Rust twin (readiness is TS only). Cursor-at-head is implied: the queue is filled from the cursors and the cursors move only after it drains; no heads read added.
- Test: ready tests updated (1 queued event gates, 0 does not; watchdog "caught" case uses 0).

## Verified
- Rust `a_retired_daemon_keeps_applying_what_the_fleet_publishes_and_publishes_nothing`: ok (repo cargo test, 8 s).
- Replica TS suite `🔁️replica/🧪️tests/🟦️.ts`: 89 pass, 0 fail (with the retired test updated).
- Ready suite: 69 pass, 2 fail; both failures are not mine (back-off tests expect 30000 ms, the policy now gives 5000 ms: a peer's edit of the back-off).

## Not done
- m01/m06 silent stalls: handed to lane STL (coordinator).
- (a) FV convergence re-verify of the 28 rows: IN3/reassertHead install had not landed.
