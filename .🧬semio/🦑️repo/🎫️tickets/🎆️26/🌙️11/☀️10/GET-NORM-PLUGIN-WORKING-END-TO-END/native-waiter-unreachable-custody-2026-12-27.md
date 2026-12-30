# Native waiter unreachable observation

Native ledger tests called an absent `revise_waiter`; this was not a renamed method. The physical waiter schema already allows `unreachableSinceMs`, and the TypeScript gate writes that observation while holding its ledger lock. Native selection previously kept the timestamp only in its own process, so other waiters could not see the same unreachable head.

The ledger now validates both waiter records, permits only `unreachableSinceMs` to differ, and atomically replaces the exact stored original under the transaction lock. Missing, stale or foreign rows are not overwritten. Native selection publishes and clears this field under that same transaction, updates its owned waiter and wire only after success, and requeues after a lost CAS. Quiet and elastic requests do not publish the observation. The existing timeout, cancellation, queue identity and ownership decisions remain in place.

This wires the native selector's existing `Choice::Unreachable` observation; it does not establish full parity with every TypeScript reachability or reshape condition. The native selector currently only returns that choice for ordinary non-growth requests whose decision reason is memory.

The existing neutral waiter fixture was checked against an independent SQLite compare-and-swap and Ajv schema oracle in `20261227T062220428Z-25772-j7t8hr` (seven assertions). Rust tests are `waiter_unreachable_transition_preserves_identity_and_conditional_custody` and `unreachable_observation_tracks_the_original_waiter_and_lost_custody`; their native execution is pending the root worker's narrowly scoped run. No Cargo build was started by this worker.
