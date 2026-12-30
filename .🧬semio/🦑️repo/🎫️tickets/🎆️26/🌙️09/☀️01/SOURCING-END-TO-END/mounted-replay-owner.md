# Mounted replay owner

The mounted app now requires the strict archive witness scoped to the current parent document and the exact inspection operation before attempting replay coverage. It refuses unavailable exact coverage before admitting or retaining an operation; it does not report payload equality as coverage. Follow-up actions also refuse because no operation is admitted.

The witness checks the inspection epoch, document incarnation, Store generation and content revision, child generation, parent identity, and operation identity. The separate `📄️docs/🦠️envelope/📥️staging/replay-ingress.rs` source is absent. Existing laws describe an ingress for one contiguous payload and a boolean match, whereas the coverage protocol needs exact classification of ordinal-indexed frames against the inspected archive. A durable per-frame archive authority and bounded ingress, cancellation, acknowledgement, and retirement remain required for a working adapter.

The mounted module and declaration references were inspected. Native compilation and lifecycle tests are pending; the source absence independently blocks compilation.

The strict-witness test now includes the missing shared JSON case matrix and independently varies the issuance frontier generation and revision. This establishes that a future retained index may only be issued against the same committed inspection frontier; it does not add an index. The parent decoder's `HistoryLog` exposes persisted transition identity, causal metadata and payload before hydration takes custody, but its records are not by themselves a demonstrated exact full wire envelope. A sound implementation must account for omitted fields and rejected history, index in bounded steps, and retire the retained evidence.

The nine shared cases were validated independently with Python. The targeted Rust test submitted through `repo test-rust` timed out after 300 seconds without a verdict.
