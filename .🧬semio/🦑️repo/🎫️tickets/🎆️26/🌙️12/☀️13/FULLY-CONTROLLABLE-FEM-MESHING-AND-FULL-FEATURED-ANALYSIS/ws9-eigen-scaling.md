# 📈 Workstream 9: mounted modal and buckling scale with `order · columns`, not `order²` (2026-12-14)

Mounted eigen admission refused every model above about 950 equations. This is the admission formula, not the solver: the mounted path already factors the stiffness with the sparse `LdltJob` and runs the block subspace iteration (`SubspaceIterationJob`) on a paged `n × m` block; only the admission charged a dense `order²` pencil (`order² · 32 · 8` bytes against the 256 MiB `SESSION_EIGEN_OWNER_BYTES`). `admits_shape` (also the only 3D check) had no real limit.

## Budget (one source, `semio-s-fem-sparse` `📄️checkpoint-pages`)

| Item | Rule |
|---|---|
| block width `m` | `min(order, max(modes + 8, 2·modes))` (`eigen_block_columns`; unchanged, now the single source the job uses) |
| growth ceiling | `min(order, max(64, 4·(modes + 8)))` (`eigen_block_ceiling`, was a private function) |
| dense blocks | `order · ceiling · 5 · 8` bytes (`eigen_block_bytes`; iterate, rhs, solve, mass-scaled basis, candidate; the `m × m` Jacobi matrices are negligible) |
| compressed matrices | `3 · (entries · 12 + (order + 1) · 4)` (stiffness, right matrix, pencil transfer) |
| factor | envelope entries `· 16` bytes |
| budget | `MOUNTED_EIGEN_OWNER_BYTES` = 674 MB, the three terms at the design point: 78 956 planar equations, 8 modes, 24 entries per equation, 24 Mi factor entries |

`SESSION_EIGEN_OWNER_BYTES` (2D process credit, `EigenWorkingStorage`) now equals it. The deviation from the requested `q = min(2p, p+8)` is deliberate: the job already uses `max(p+8, 2p)` (11 columns for 3 modes instead of 6), which the convergence work in ws5 depends on; memory is linear in `q` either way.

Factor fill is bounded exactly, before any factor exists, by the row envelope of the matrix in its given order (fill never leaves it): `EnvelopeScan` (`🗃️storage-and-ordering`), resumable (16 384 entries per step, one fuel each, progress reported, cancellable, no allocation but one `u32` per equation). It matches a scipy LU: `luLowerEntries <= envelope`, equal for a natural-order grid.

## Where it is wired

- 2D `eigen-stages`: new first phase `Envelope`; `admits(order, entries, mode)` replaces the `order²` bound at `begin_eigen`; `admits_factor` re-checks with the measured envelope (`fem2d.eigen-factor-storage-limit`). The assemble and factor phases now report progress (`SecondaryAssembly::elements_done`, `LdltJob::progress`, constant time).
- 3D `modal-and-publication-stages`: new stage `Envelope` between `BeginLdlt` and `Ldlt` (`step_envelope`), plus `fem3d.numerical-modal-storage` at `step_begin_ldlt`; same budget. (`LdltJob::input` exposes the factor input.)
- Not touched: the solver settings wiring of another agent (`with_tolerance(settings.eigen_tolerance)` stays as found).

## Found on the way (mounted path was quadratic in the mesh)

`MountedModelBuild::model_region_node_coordinate` searched every model node, including the region nodes already pushed, for a coincident document node: O(nodes²) steps (58 M at 10 000 nodes; a 50 000 triangle mesh needs 700 M). It now searches the document nodes only. Without this no region mesh above a few thousand nodes reaches the solver.

## Tests

- `semio-s-fem-sparse`: `envelope_scan_matches_the_row_envelope_and_bounds_the_scipy_factor` and `eigen_storage_budget_matches_the_independent_derivation`; vectors `🧪️tests/🧫️fixtures/🧱️eigen-envelope` and `🪣️eigen-budget`, written by `ws9-eigen-scaling.py` (`envelope`, `budget`; SciPy 1.18.1 `splu` and independent integer arithmetic). 14/14 pass. `semio-s-fem-sparse-subspace` 24/24, `semio-s-fem-analyses-model` 10/10.
- 2D session, `mounted_modal_admits_twenty_thousand_equations_and_matches_scipy_eigsh` (`#[ignore]`, about 18 minutes in a debug build; run with `-- --ignored`): a 201 by 51 node structured plate, 20 498 equations, pinned at two corners, driven through the whole mounted pipeline exactly like the job bridge (units back to back, 16 MiB per-turn grant). Oracle `ws9-eigen-scaling.py plate`: independent CST assembly and `scipy.sparse.linalg.eigsh(sigma=0)`, eigenvalues 2.2239196, 67.084411, 77.379257 (vector `🧪️tests/🧫️fixtures/🎼️eigen-scaling`); asserts agreement to 1e-5, the measured envelope and entries, and `eigen_storage_admits`. The structured mesh makes the vector independent of the production mesher (which other agents are changing).
- `eigen_admission_scales_with_columns_and_fill_not_with_the_square_of_the_order` (fast).
- Test harness: `OriginalNumericalFixture::with_stock` (a fixture with a stock of copied bytes and fuel large enough for 10^9 units; the default pays for about 10^6 units and 10^8 fuel, which silently stalls any large solve: assembly at element 12 482, factor at column 10 647).

## Status of the measurements

See the end of this file for the final run (the machine ran out of disk during the last verification).

## Problem 2: `mounted_quadratic_region_matches_the_cold_solve_through_the_whole_pipeline`

Does not reproduce: it passes (17.8 s, `-j 4`, 2D workspace). The panic quoted in ws5 (`model-build-job` 364) was the eager `triangle[cursor]` in `RegionElementNodeOwner`: `quadratic.map_or_else(|| triangle[cursor], ...)` is lazy now and `pending_region_element_nodes` is `[Option<String>; 6]` (ws6 fixed it; the ws5 report predates that). The slot resizing was not the cause. The test stays as the regression.

## Open

- A 3D 20 000 equation run was not done (the 3D house child already needs more than 30 minutes in debug); the 3D change is compile and budget level only.
- Unordered meshes: the envelope bound is exact for the order given. A mesher order with a large bandwidth is refused (`...factor-storage-limit`) instead of exhausting memory; an RCM pass inside the mounted eigen entry (`rcm_order` exists, mapping `visual_equation_indices` through the permutation) is the follow-up that would admit them.
- Per-turn production grants (16 MiB) were enough for the 20 498 equation solve here.
