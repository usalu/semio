# Spatial Pause diagnostic

The observed browser artifact is an older 3D cut: its status says Compressing (3/3), while the current 3D run declares four stages, including Preparing, and would label compression (4/4). It cannot establish current-source behavior.

In the current generic run panel, status text and button legality derive from the same ledger state. A Running ledger enables Pause; accepting Pause immediately changes the ledger to Paused and stops scheduling. A disabled control with Running text can still reflect UI dispatch pending, stale rendering, a different surface, or blocked event delivery, so the old observation does not identify which occurred. The diagnostic did not establish the action result or current-source state.

A remaining current-source latency boundary is concrete: after its last yield check, `SpatialNester::step` calls synchronous `refresh`; compression calls `squeeze.overlapping`, which sorts and sweeps potentially many pairs without another yield. Reduction and individual lane units also perform work between checks. Large input can therefore delay the next opportunity to service Pause, but this inspection does not prove that was the observed delay. A correct fix requires resumable overlap/reduction work and preserving an internally consistent published frame. No product files were changed.
