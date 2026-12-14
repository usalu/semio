# IFC writer row admission scratch ZAB

ZAB is a narrow successor of zm-transfer composite bcb830add5631d6c54920251a6c35e90b7bb174a44201706a59d58fccd132551. Ifc::reserve_part21_row_step now acts on the writer's own existing Part21Builder vector and delegates actual contiguous growth to RetainedWorkLedger::reserve_vec. The step charges Work, forwards the original retained award, consumes the exact copy, retained-capacity and release receipt, and debits failures with the recorded receipt. It does not expose a caller-supplied mutable builder. Its documented contract requires source and graph custody to be established separately.

A staged regression checks denial at zero capacity, preserved empty builder, and eventual paid backing. It has not been compiled or run; it does not yet test growth of a populated builder, allocator excess, cancellation, or ZY payload transfer. The method is a concrete reservation step, not an issued graph permit. StagedExport must still bind its mutable writer to its issued read, route the paid slot and ZY donor into append_reserved, preserve dedup/cache semantics and retain the whole graph. No point instance or ID is published by this stage.

The writer examples crate receives a direct dependency on the existing retained-work crate. Four checked-in lockfiles containing that package were updated with the one dependency edge; the retained-work package already existed in each lock. A name-level traversal of each recorded lock graph found 17 reachable names from retained-work and no path back to the examples crate; Cargo resolver verification remains outstanding. The model lock postimage starts from zm-transfer, not live.

Postimage SHA-256:

- IFC writer: 01fb1a7ef16dad6c0c1bd5e0ff6dbd09dfe1231277ff3058306d4d14b1d74fcf
- examples manifest: 89edc100689b9fb80155c38ab6f0704dd2ebf32544c039260912002029ea4a95
- model lock: edd3f4e6064c7c5b88cc463892f79b419e149b5ee1b5e76bd9d6b7d7e15493e1
- BIM bridge lock: fc9c2247381d09d72df348ea669f0c9ad3f4ebf256c6e937d6bb710271d69e60
- stdio IFC lock: 26168a9c73fde8af6258923eba3daef83b2d8fb942981e5e267282125291d1ef
- hub lock: f605bb9ffd2d57e2d34dd4a1f54da2ac87a4adde76ccfb594b66a1c0df8fb5ae

No Cargo, compiler, syntax check, heap instrumentation, language-neutral fixture or third-party verification ran. No IFC root or editor page changed.
