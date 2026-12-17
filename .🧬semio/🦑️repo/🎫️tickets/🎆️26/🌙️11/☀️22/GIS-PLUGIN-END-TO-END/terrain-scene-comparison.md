# 🏔️ Terrain Scene Comparison

The incremental terrain scene exporter computes face and vertex ranks for a compact mesh. The viewport materializes a compact mesh through the shared surface terrain implementation. A regression test compares every position, normal, UV and index from these independently assembled representations, using the language-agnostic missing-sample fixture (parsed by serde_json) and a maximum 65×65 grid. It includes empty and sparse surfaces and checks row-by-row preparation completion.

The targeted `repo test-rust` run initially failed before compiling due to a stale installed repo binary. Its automatic reinstall succeeded, but a second native CLI run failed before compilation with `Tool execution failed: Ledger(Kind(InvalidData))` during Cargo capacity admission (run 20261215T190933367Z-29725-ompd7u). The comparison remains unverified pending ledger repair.

A read-only `repo test-file --dry-run` cannot route this inline Rust unit test because it is not an independently declared test target. `repo cargo --store=isolated` isolates the build store but still uses host-capacity admission; Cargo offload happens after ingress. No independent safe route around the faulty ledger was established.

The compact Request schema omission was identified by the hydration agent. A third run using `SEMIO_OFFLOAD=never` bypassed the incompatible field and began compiling the inference crate dependency chain in a fresh lane (run 20261215T191745822Z-44985-cou7am); test result pending.
