# 🎯️ Workstream 2: Engine Accuracy (2026-12-13)

All of this lives in `semio_s_fem_analyses`, in `✏️s/🔨️modules/🏗️fem/⚙️engine/🧮️analyses` under `⚙️solver-settings`, `🧭️principal-stress`, `🪞️stress-recovery`, `🎯️zz-error` and `🪜️adaptive`.

## What it adds
- **Solver settings.** `SolverSettings {solver: Direct|Iterative, tolerance, max_iterations, preconditioner: Jacobi|Ssor, residual_limit, eigen_tolerance, eigen_max_iterations}`. It is threaded through `solve_multi_case`, `modal` and `buckling`.
- **Progress and cancellation.** `solve_multi_case_observed` reports progress per PCG iteration and can be cancelled.
- **Typed errors.** `NotConverged`, `ResidualExceeded`, `EigenNotConverged` and `Cancelled`.
- **Plane strain.** It adds `szz`, and von Mises now includes it.
- **Tri6.** Tri6 recovery and its assembly path.
- **Stress results.** Principal stresses: `Principal1`, `Principal2`, `Principal3`, `MaxShear` and `PrincipalAngle`. Nodal stress averaging is now weighted by element area (2D) or volume (3D).
- **ZZ error.** `zz_error` gives per-element η and a relative error %.
- **Adaptive refinement.** `adaptive_size_points` and the `adaptive_solve` loop, with progress and cancellation.

## Tests
- `semio-s-fem-analyses`: 52 of 52 pass, 21 of them new.
- `semio-s-fem-sparse-pcg`: 30 of 30 pass.
- `semio-s-fem-sparse-subspace`: 20 of 20 pass.
- The cross-check is the numpy oracle `accuracy-oracle.py`, whose output is the fixture `🧪️tests/🧫️fixtures/🎯️accuracy/🔣️.json`.
- The ZZ convergence rates for Tri3 match the true error rates.

## Open
- The tests of `static`, `elements2d`, `assembly` and `model` were blocked by the shared cargo lock and have not run.
- The artifact bridges don't compile yet, pending the schema work.
- The eigen tolerance is not persisted in the subspace checkpoint.
