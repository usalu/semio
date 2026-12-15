# Daemon progress for change sets (lane ATM)

Draft only. The Rust daemon is in flight 86's closure, so nothing here touches it before LANDED.

## Shape
The daemon progress notice gains `sets: {open, waiting, staging, held}`.
- `open`: sets with at least one member in the manifest that are not committed or released.
- `waiting`: open sets with a member whose blob is missing (inside the 60 s wait or the 300 s abandon window).
- `staging`: sets whose blobs are being fetched or hash-verified now.
- `held`: sets held whole by the room check (`blocked:disk-short`) or by the publish hold (slice budget 0).
Invariant: `waiting + staging + held <= open`; a set is counted in exactly one of the three.

## Sources
- Rust: `Sets` in `engine-sets` already tracks marks, ledger and gate records; add `Sets::counts(now) -> SetCounts` read by the daemon beat. `SetTurn` supplies `held` after each `gate_sets` call.
- TS: `gateSetsV1` keeps the same per-replica state; add `setCountsV1(replica)` next to `takeSetsAppliedV1` and expose it in `StatusReportV1.sets`.
- Schema first: `SetCounts` in the tiers schema (en/de descriptions), one vector row set (sets with mixed states) checked by the Python oracle.

## Cancellation and progress
Counts are read-only and cheap (no I/O); the apply loop already carries progress and cancellation.

## Order
1. Schema and vectors (tiers, closure: draft).
2. TS `setCountsV1` and status field (replica, live, with a test in `🧳️change-sets-fleet.ts`).
3. Rust `counts` and the daemon beat after LANDED.
