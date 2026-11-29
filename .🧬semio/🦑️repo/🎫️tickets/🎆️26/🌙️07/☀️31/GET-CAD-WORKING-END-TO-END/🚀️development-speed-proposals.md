# 🚀 Development Speed Proposals (2026-11-29)

1. Checkout outside `~/Documents` (e.g. `~/semio`): macOS privacy gating of Documents stopped all reads from about 04:50 on 2026-11-29 while a permission dialog was open. Zero-touch setup should refuse or warn on gated locations and state the needed grant.
2. One host build broker for every agent: one queue, one shared target store, jobs sized by cores and memory. Seven to eight cargo runs at once on 10 cores made the hub wasm take 95 minutes and recompiled the same framework crates in several folders.
3. Immutable source snapshots per build: live edits by peers broke or invalidated builds (dwg-read, guest-contract, projection signature).
4. Working fleet offload for rustc units, so a 16 GB Mac does not compile about 850 crates alone.
5. Smaller plugin closure: thin cad component over a shared framework component instead of a 300 MB wasm (ticket SPLIT-PLUGIN-WASM-INTO-SHARED-FRAMEWORK-COMPONENT already exists).
6. Cached prebuilt tools (native transpile, preview2 shim, wasm-bindgen, session and cad_geometry bindings) provisioned by `repo tools setup`.
7. Native plugin boot harness to catch boot faults before a wasm build (ticket REPRODUCE-PLUGIN-RUNTIME-FAULTS-NATIVELY-IN-SECONDS already exists).
8. `repo` graph without a blocking memory gate for narrow runs: one `repo run` read the graph for 21 minutes; `repo cargo` was cancelled externally.
9. Runner routing owned by the project config, so vitest suites never run under bun, and an error instead of "Ran 0 tests".
10. Per-owner validation of committed descriptors at land time, so one stale descriptor never blocks catalog generation.
