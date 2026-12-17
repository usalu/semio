# WGPU Worker Close Stall Review

The exact 60f browser shutdown sampled native `closeOriginalFrame` through 262144 attempts. Receipt progress ceased after approximately 300 attempts while all grants remained large; the later receipts carried no work or retained effects. All stock exchanges were successful `receive-batch` calls, so the loop was not a stock admission retry.

A concrete cyclic wait exists in the source: `SceneSurfaceRetirement::close_local_step` posts an exact component-surface request and waits for the host to publish and acknowledge its terminal state. `OsHost::advance_component_surface_close` is the consumer, while the new Worker phase previously waited for the UI close to complete before retiring the host and never ran that consumer. The existing original-turn fixture explicitly serves component-close requests after each surface close turn.

Worker close now first closes presentation frame owners, clearing the existing pending-presentation admission fence, then advances the host component-close owner, then advances the UI retirement. This retains the existing exact token and terminal witness checks. The measured stall was not instrumented by native phase and this specific cycle remains a source-proven cause, not yet the observed frontier. Compilation and a fresh browser run remain required.

The phase advances both the host and UI owners on each opportunity rather than returning immediately when the host remains pending, so either can satisfy a dependency of the other. The host world-close path checks its context cancellation; whether the actual cleanup context triggers that condition is not established by the old scalar trace. A fresh compiled observation is necessary.
