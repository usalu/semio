# Crates over the source boundary (2026-12-24, not started)

`check-budgets.ts` (now under the repository limits' cfg sets: host, wasm component, browser). Limit 4,000 active lines and 262,144 bytes. No claim covers any of the four folders; all had edits within the last two days, so ask the owning ticket before cutting. Line counts are per module of the largest cfg set. "Blocks" means the dependents in the named lock; which playground builds that stops was not run.

## `semio-framework-3d` 7,083 lines, 424,309 B (177 %)
Ticket seen: `GET-LOWPOLY-WORKING-END-TO-END`. Blocks: 19 crates in the framework lock (brep analysis, mesh journal, mesh tests, …).
`🥽️mesh/🎛️operations` 3,844 lines and `🛠️modeling` 3,177 lines do not reference each other by path (read, not compiled).
1. `…-3d-mesh-modeling`: `🛠️modeling` (3,177 lines, 254,581 B: close to the byte limit, so take `🧵️modeling-job` 365 lines separately if it grows).
2. `…-3d-mesh-operations`: `🎛️operations` without the base (about 3,000).
3. `…-3d-mesh-polygon`: `🎛️operations/🧱️polygon` 709 + `⛽️stepping` 105, below both.
`3d` keeps re-exports. To check: modeling is a private module with `impl MeshModelingOps for HalfedgeMesh` (the trait must move with it).

## `semio-renderer-projected-linework` 5,369 lines (134 %)
Ticket: none specific found. Blocks: 62 crates in the root lock, through the wgpu icon export and icon host, among them `semio-renderer-wgpu`.
Modules under `📐️projection` use only `hash` (and `brep` its own submodule).
1. `…-linework-regions`: `regions` 1,240 + `union` 249.
2. `…-linework-topology`: `topology` 689 + `cleanup` 885.
3. `hash` (48) mounted by each, or its own crate.
Remaining about 2,310.

## `semio-ui-retained-tree-tree` 4,383 lines (110 %)
Tickets seen: CAD and raster end-to-end. Blocks: 118 crates in the root lock, among them `semio-renderer-wgpu`.
`🔀️reconcile` has `impl UiTree`, so it cannot leave `🍃️nodes`.
1. `…-tree-content`: `🎨️paint-content` 474 + `🧊️canvas-content` 226 (no `super`/`crate` paths).
2. `…-tree-node-model`: `🧩️node-model` 362 (to check: it has no `impl UiTree`; its imports were not traced).
Remaining about 3,320.

## `semio-framework-3d-mesh-document` 4,025 lines (101 %)
Ticket seen: `GET-LOWPOLY-WORKING-END-TO-END`. Blocks: 22 crates in the framework lock (all of 3d above it).
`🎨️surface` (1,600 lines) has `impl HalfedgeMesh`, so it cannot leave without a trait.
1. To pass at once: `🛞️inertia` 149 lines into its own crate, re-exported (no `super`/`crate` paths).
2. To get to about 3,300: also `📇️polygon-source-capture` 213 + `🎨️metadata` 330 + `🔺️polygon-triangulation` 176 as one crate below; they start with `use super::*`, so their imports must be listed first.
