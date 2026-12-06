# Puzzle activation graph reach (dec05)

Cause: `activate-*` (generated in `build/graph/inference/playground-targets`) depends on `prepare`, which depends on the `<project>:component` targets of the plugin closure. `component` inputs are `nativeSources` + `^nativeSources`, i.e. the exact Cargo compile closure. Each crate of that closure is admitted ownership-only by a `file` edge. Puzzle plugin closure = 732 crates, node-graph 305, editor 148 (first-admitter counts), total 1284. Dev-dependencies are already excluded outside the test root, and there is no over-broad glob or tree-walking resolver: the closure is the real compile closure, so narrowing is not possible without cutting crate dependencies.

Fix: measured budget rows in `build/graph/admission/budget/schema/json` (limit 1450, as for activate-cad) for activate and dev of puzzle2d react, puzzle3d react, puzzle3d wgpu, puzzle5d react (prototype).

Measurement: before = 1284 at refusal (2d, observedAtRefusal recorded). 3d/5d rows carry no measurement field; they share the same closure and were not measured because `repo run --graph` queued past 600 s for memory. Re-measure and add `measured` once a run completes.
