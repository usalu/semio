# NodeGraph member-open convergence

The failed NodeGraph owner `20261227T013558283Z-44301-011ick` reports a single Rust error: `next_open_demand` was not a member of `MemberOpenOperation` at `🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs:883` (`20261227T035357002Z-95081-vd8z46`).

The live shared trait now declares the same method and compatible signature at `🏪️store/🧩️composition/🚪️open/🦀️.rs:148`. The current implementation specializes the demand for the RetireInput phase. Both files were modified at 03:44:59 UTC; their current SHA-256 values are `f91087b2c5d16ed7911e6cba1737374d276568cc884b63ea1ebb5fd3a4536e08` and `ab3a2e133facdd0679a566531b512193b0ad762c4dcd3d50e64157677ce171e0` respectively (`20261227T035411430Z-95551-d8uswa`). The source seam is now coherent, but a fresh compiler result has not been observed. No source was changed or build started in this audit.
