# Retained List Nest Wiring

The live retained list-diff owner referenced the existing nested patch protocol without mounting it or declaring its associated nest type. The patch owner now exposes that protocol and selects the existing `NoNest` for ordinary patches. Its nested macro form wires a typed adapter to the existing funded `ListNest`, preserving preflight, commit, and child-first closure. Existing nested neutral and cold-oracle tests exercise this path. The coordinator is restoring the independent lower `ListDeltaView` contract; native compilation and the nested tests remain pending.

A read-only scan found no handwritten `RetainedRowPatch` implementations outside the generating macro. The lower `ListDeltaView` contract has since been restored by the coordinator. The differential tests were not launched while host headroom was negative and an existing Cargo grant had three pending growth requests; they remain required verification.
