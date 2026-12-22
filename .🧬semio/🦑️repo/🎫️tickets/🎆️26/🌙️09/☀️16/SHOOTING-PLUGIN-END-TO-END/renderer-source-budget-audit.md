# WGPU Renderer Source Boundaries

The ticket-owned `renderer-all-budget.mjs` used `readRustSourceClosureV1` and `rustSourceCountsV1` with the pinned compiler's `wasm32-unknown-unknown` cfg to measure 109 WGPU engine library manifests. No closure exceeded its checked byte, file, or active-line limit; all reads completed. Eight manifests without a per-crate declaration were compared to the 262,144-byte, 32-file, 4,000-line default, so this scan is not a substitute for the actual Cargo compilation graph or per-unit overrides.

The closest measured owners were `semio-renderer-wgpu-shell-actions` at 260,919 / 262,144 bytes, `semio-renderer-wgpu-shell-pointer` at 3,871 / 4,000 lines, and `semio-renderer-wgpu-scene-state` at 3,839 / 4,000 lines. These are point-in-time observations of the live tree.
