# Two Lane Custody Audit

For `q2e1a2e` and `qef64dc`, the live-marker directories were empty, the lane claim files absent, and the metadata had no restart hold. These are point-in-time observations and do not establish future exclusivity.

Each lane has a canonical `.cargo-store.json` binding to its `t/<recipe-id>` target. Neither bound target has a `lane.ledger` destination marker. A marker under each lane's separate `t-ce555540` target names that different target and cannot establish the bound target's destination. The read-only `unproducedTargetV1` returned false for both exact bindings. Consequently the retention owner requires the missing target marker; an earlier bounded scan failure is also possible because the collector suppresses its underlying error.

`removeIdleLaneV1` takes the lane claim and calls `retainRemovedLaneV1`, which requires authenticated destination and ledger evidence before deletion. No safe authoritative reconstruction or independent retirement owner was established. Nothing in either lane was changed.
