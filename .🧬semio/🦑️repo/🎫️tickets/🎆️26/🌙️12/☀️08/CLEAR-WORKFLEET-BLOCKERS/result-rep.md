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

## Not done
- (a) FV convergence re-verify of the 28 rows: IN3/reassertHead install not landed when I looked; not re-run.
- m01/m06 stalls (publish:outbound / apply:materialise for 6 h) not diagnosed; readiness bound 2000 still lets a small queue build on a torn tree (consider a closure-based wait).
