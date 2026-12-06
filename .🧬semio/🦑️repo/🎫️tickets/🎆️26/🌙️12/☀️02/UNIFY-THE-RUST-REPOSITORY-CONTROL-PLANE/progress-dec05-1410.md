# Control plane progress · 5 December 2026, 14:10 CET

## Delivered and measured

| Public operation | Prior median | Rust candidate median | Scope |
|---|---:|---:|---|
| Tree from outside selected checkout | 1,417 ms | 36.6 ms | 32 bundles, corrected identifiers |
| Export from outside selected checkout | 824 ms | 31.4 ms | Same selected-root fixture |
| Scoped subtree | 479 ms | 9.74 ms | Checkout with about 10,800 sibling files |
| Standalone goal projection | 490 ms | 8.15 ms | Same checkout |
| Tree file assembly | 238 ms | 41.4 ms | 768 independently enumerated TypeScript records |
| Semio task cache status | 5,639 ms | 464 ms | Five interleaved pairs on the same macOS Store |
| Warm snapshot lane | 16.83 s | 5.50 s | 184,624 entries, identical digest |

The tree now emits physical definitions with canonical IDs and ranges. Snapshot workers accept cancellation while waiting for input. Files whose timestamps and sizes are restored are checked by content. The cache command returns the same counts through the Rust Store and supports cancellation. Two stale expected tree digests were corrected after two generations of Rust and the independent Go builder agreed on the emitted bytes. A generated-path search benchmark had empty positives and has been discarded. Its replacement rejects empty positives and exercises both positive and negative searches.

## Integrated build and schedule

The last optimized release (08036a712e99) built for macOS ARM64, Linux ARM64 and Windows AMD64. macOS and an Ubuntu guest ran qualification. Windows has a verified PE executable. The enrolled Windows worker stalled acquiring source, and the scoped fleet query returned no eligible peer. Native Windows execution remains outstanding.

A newer registered build (5aaddb279f60) has a sealed source checkout. All 708 monitored inputs matched both physical bytes and the source manifest. At 14:10 CET the optimized macOS build was in progress. The next milestone is to exercise public query, cache and snapshot commands on that executable. Estimate 15–45 minutes from 14:10 if the compiler keeps its disk reserve. This is a planning estimate. Windows execution depends on a working worker. The complete Rust migration, dashboard interaction coverage and platform fleet qualification have no defensible completion date yet.

## Capacity

All four available agent positions have assignments. Work is divided among release/storage, inventory performance, independent qualification, and integration. The host reported 10 logical CPUs, 16 GiB RAM, 1-minute load 11.38 and about 4.6 GB available disk. Load average is not CPU utilization. Releasing a verified superseded source checkout recovered 1.52 GB while preserving reconstructable cross-platform evidence. Compiler concurrency is bounded by disk reserve. Independent tests and source analysis can proceed concurrently.

## Next bottlenecks and durable engineering changes

A 10,804-file diagnostic measured 94 ms for traversal and 548 ms for traversal plus typed record construction. The inventory work is targeting that measured difference. The search work adds an exact-preserving rejection step and an independent 1,456-case Unicode oracle. Full-checkout release latency still needs measurement.

1. Give each command a machine-readable contract shared by the human dashboard, CLI and agent transports. Include locale, progress, cancellation, exit codes and events. Run one neutral fixture through every implementation and transport.
2. Keep the sealed-source manifest and binary digest with each qualification. Cache compiler outputs by the complete input identity. Schedule by physical disk reserve as well as jobs and memory. This lets several agents reuse one verified build.
3. Keep a small, fast affected-test lane and a separate native-kernel qualification lane. Require nonempty positives, expected negatives and identical output before accepting any performance result. Store timings by phase and make cold startup, dense inventory, interaction and cancellation separate budgets.
4. Expose one fleet capability query with OS, architecture, toolchain, source readiness and last productive progress. Surface the same events in the TUI and the agent protocol so a stalled worker can be identified and eligible jobs can move without guessing.

[Selected roots](tree-export-selected-root.md) · [Scoped projections](scoped-tree-projection.md) · [File attachment](tree-file-attachment.md) · [Search evidence](tree-fuzzy-query.md) · [Cache status](native-task-cache-status.md) · [Snapshot verification](fused-snapshot-copy.md)
