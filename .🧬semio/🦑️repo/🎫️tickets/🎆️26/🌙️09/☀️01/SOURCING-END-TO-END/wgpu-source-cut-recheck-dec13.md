# WGPU source cut and acceptance fixture recheck — 2026-12-13

The managed WGPU renderer route still calls `withHeldRunSourceCutV1`, but the live source-cut module no longer exported it. The existing real temporary snapshot law failed before the repair. Restored its renderer-only scoped bridge using the issued WGPU Original, matching profile and checkout, exact source origin and digest, and the existing shared-generation snapshot holder. The cut is removed after the callback or cancellation and is not marked as an explicitly selected retained preparation. Existing renderer publication validation remains unchanged.

The registered light Bun run passed eight tests and 49 assertions across `wgpu-run-source-cut.test.ts`, `wgpu-artifact-observation.test.ts`, `wgpu-managed-boundary.test.ts`, `wgpu-renderer-http.test.ts`, `wgpu-viewer-acceptance.test.ts`, and `wgpu-restock-acceptance.test.ts`. These check scoped source custody, schema, foreign and cancelled sources, renderer response bytes, managed service/receipt binding, artifact digests, viewer address and English/German fixture alignment. `repo limits` passed the production source-cut file.

These are fixture and local HTTP checks; no WGPU compiler, browser activation or live acceptance was run.
