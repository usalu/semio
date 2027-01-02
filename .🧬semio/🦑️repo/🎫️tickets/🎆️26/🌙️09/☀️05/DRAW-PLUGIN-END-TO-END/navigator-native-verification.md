# Native navigator verification

- The existing managed Rust test run `20270101T044859928Z-93161-1ljt5g` was still running with verdict `unverified` when inspected.
- The run includes the shared navigator layout, drag, and key cases and the rotation fixture test. No duplicate Cargo run was started.
- Fleet status showed host memory pressure and a capacity queue. A separate read-only registered-tool invocation also waited for capacity and was cancelled.
- No source compile defect was established by this inspection. The native parity result remains pending the existing run.
