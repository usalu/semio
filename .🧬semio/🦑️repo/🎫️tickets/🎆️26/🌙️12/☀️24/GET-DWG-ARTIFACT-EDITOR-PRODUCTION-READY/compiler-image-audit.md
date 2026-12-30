# Compiler image pressure audit

At 2026-12-27 09:03 UTC, descriptor PID 79263 held the compiler image and mapping shared. PID 81302 held the same image and exclusive Cargo custody on lane `qf3ff80`, while awaiting memory growth; no resource lease waiter was reported. Neither that lane nor the claimed `p440a3e` is an idle candidate.

The compiler owner `readPoolV1` and `planSpaceEvictionV1` identified one candidate: retained lane `qf18d47`, unclaimed and unheld at census, 3,387,894,867 logical bytes, last used recently. Its `lane.json` identifies crate `semio-plugin-describe`, the current chat agent, and source cut `135cdccd8903`. Verify its emitter publication and waiting-run selection before any retirement. Its reported bytes are logical, not a guarantee of physical blocks freed.

The native recovery owner first holds waiting-run lanes, then runs the single-flight collector and `shedIdleLanesForHeadroomV1`, which checks same filesystem and takes per-lane custody, retaining receipts before removal. A standalone removal should not replace that original custody path. The alternate release-install scratch preview is enabled by `SEMIO_CARGO_INSTALL_SCRATCH_PREVIEW=1`; retirement requires the exact fresh preview stamp and exclusive writer custody. No cleanup or storage mutation was performed during this audit.
