# Spatial stock pin reconciliation

Replacing the spatial problem previously mapped pinned instance IDs even when their fixed placement was discarded because its stock copy or kind no longer existed. The checkpoint retained a ghost pin. Pinned IDs now survive only with their carried fixed bodies; removed-instance holds still map independently.

The regression compares otherwise identical free and pinned solver checkpoints after stock-copy count reduction and stock-kind removal, then resumes the solver and validates its layout. Native compilation and execution remain pending the shared build queue.
