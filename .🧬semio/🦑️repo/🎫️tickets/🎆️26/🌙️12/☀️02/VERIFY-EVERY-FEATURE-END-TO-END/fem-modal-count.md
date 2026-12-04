# FEM Mode Count Reduction

The settings mutation updates document analysis settings independently of results-window configuration. A stored modal index of 3 remains in the window when the modal count changes from 4 to 2. The 3D render passed that index into result_request, whose explicit range guard returned fem3d.results-mode-missing; render converted this into a fatal fem3d.results-source refresh error before invoking the solver.

The shared supported_mode_index projection bounds modal and buckling display indices by the corresponding current document count while retaining the stored preference. The 2D and 3D panel, scene display and mounted job request use the same projection. An empty count projects to zero without underflow; the low-level result_request validation remains intact.

The shared result-projection fixture has five supportedIndices cases and a Rust test that consumes them. Bun independently checked the fixture expectations. The Rust regression and rebuilt browser have not been run in this investigation because heavy Cargo and a duplicate browser were excluded.

The independent SQLite fixture projection agreed with all five cases, and the nine affected Rust files passed a pinned rustfmt syntax read. A fresh Hub FEM browser component build is waiting for capacity, with a matching browser watcher configured to repeat both count-reduction cases. [Build and acceptance evidence](fem-result-index-bounds-2026-12-04.md)
