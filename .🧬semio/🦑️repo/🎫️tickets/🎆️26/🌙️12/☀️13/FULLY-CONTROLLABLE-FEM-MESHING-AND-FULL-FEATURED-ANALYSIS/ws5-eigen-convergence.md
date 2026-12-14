# Workstream 5: eigen solver convergence (2026-12-13)

## Symptom
`modal` on the 2D demo (frame plus 32-triangle slab, 73 free dofs, p = 3) stopped with `EigenNotConverged` (residual 0.36 after 200 iterations; 0.87 after 100) once WS2 gated the solver on convergence. The test run took 261 s.

## Root cause
Not the residual, the iteration count or the guard band; those are correct (residual is `‖Kx-λBx‖/(‖Kx‖+λ‖Bx‖)` over the p requested pairs only, mass-scaled through the K-orthonormal Ritz basis, iteration resets only when the subspace grows).

The pure path `subspace_iteration_within` (and `analyses::eigen_pairs`) ran every pencil with the spectral shift meant for indefinite right matrices: `σ = 0.1·ρ`, `ρ` the power-step estimate of `K⁻¹B`. For the demo `ρ = μ1 = 0.12` (λ1 = 8.35) while the wanted `μ2, μ3 ≈ 5e-4, 3e-4` and `μ12 ≈ 3e-6`. The convergence ratio `(μ12+σ)/(μ3+σ) ≈ 0.97` makes 200 iterations insufficient. A mass matrix is positive semidefinite and needs no shift. The mounted jobs already knew this (`with_positive_semidefinite_right()` in 2D `eigen-stages` and 3D `modal-and-publication-stages`); the pure reference and the engine bridge did not, so oracle and mounted job diverged.

Ruled out: residual over q instead of p; wrong norm or scaling (unit-invariance test with `k=4e9, m=7` and `1e-3, 1e5` passes); iteration counter not resetting; buckling needing special handling (buckling keeps the shift, the `-Kg` matrix is indefinite).

## Fix
- `subspace_iteration_within(.., tolerance, right: SubspaceRight)`; new `SubspaceRight::{PositiveSemidefinite, Indefinite}` in `🎵️subspace/🏃️run-and-publish`. `PositiveSemidefinite` starts with `shift = Some(0.0)` exactly as the mounted job does. `subspace_iteration` and `subspace_outcome` stay `Indefinite`.
- `analyses::modal` passes `PositiveSemidefinite`, `buckling` passes `Indefinite` (`eigen_pairs` takes `right`).
- `SubspaceIterationJob::with_tolerance(f64)` added (job-core), same semantics as the pure function.
- `eigen_max_iterations` default stays 200.

## Tests (failing first)
- `subspace_within_converges_on_the_frame_and_slab_pencil_like_scipy`: fixture `🔢️sparse/🧪️tests/🧫️fixtures/🏗️frame-slab-pencil/🔣️.json` (the engine's own K and M of the demo, eigenvalues 8.3522, 1806.28, 2989.32 from `scipy.linalg.eigh`); failed before, passes within 40 iterations now.
- `subspace_within_is_invariant_under_stiffness_and_mass_units` (analytic chain, three unit systems).
- `mounted_job_carries_the_named_tolerance`.
- `modal_converges_on_a_coarse_slab_in_every_unit_system` (analyses, 32 triangles).
- `scratch_demo_modal_coarse` (2D engine, `🎵️modal-buckling/🧪️tests/🔬️unit`): 261 s failure to 3.8 s pass.

## Results
`semio-s-fem-sparse-subspace` 23/23, `semio-s-fem-analyses` 61/61, `semio-s-artifact-fem-2d-engine` 34/34, `semio-s-artifact-fem-2d-editor-results-window` 28/28 (modal and buckling included).

## Open
- Mounted jobs still hard-code `max_iter = 30` and the default tolerance in `2D eigen-stages` (L187) and 3D `modal-and-publication-stages`; `SolverSettings.eigen_tolerance` and `eigen_max_iterations` do not reach them. `with_tolerance` is ready; wiring is in the session crates (other agents' area).
- The tolerance is not persisted in the subspace checkpoint (restore resets to the default).
