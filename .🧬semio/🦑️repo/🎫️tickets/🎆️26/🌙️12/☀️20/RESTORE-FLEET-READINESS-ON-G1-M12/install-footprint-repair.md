# Install Footprint Reconciliation

The retained m04 Rust queue implementation excluded grants with an unknown footprint from install-time memory reclaim. The live Rust version had lost that filter, while the TypeScript implementation and shared eight-case fixture retained it. Restored the filter without replacing the later physical-charge reporting changes.

The independent Python fixture oracle returned the expected eight decisions, including refusal to lend unknown footprints. The live TypeScript evaluator also matched all eight fixture results. The modified Rust implementation has not yet been compiled or run against the fixture, and the active setup build captured an older source tree. Blocker g1-m12-1083 remains open until the Rust and readiness checks complete.
