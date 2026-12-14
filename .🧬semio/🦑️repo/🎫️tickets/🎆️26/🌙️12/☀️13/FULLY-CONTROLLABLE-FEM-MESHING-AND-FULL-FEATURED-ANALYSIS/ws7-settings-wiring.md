# Workstream 7: document settings drive the solve (2026-12-13)

## Conversions (one per dimension)
- `solver_settings(doc) -> SolverSettings` in `fem2d_engine::solver_settings` and `fem3d_engine::solver_settings` (new folders `⚙️solver-settings` in both engines). Defaults come from the schema accessors.
- 2D only: `plane_kind(doc) -> PlaneKind` from `analysis.formulation`.
- Replaced every `SolverSettings::default()`: cold `fem2d_solve_all` / `fem3d_solve_all`, `fem2d_modal`, `fem2d_buckling` and the 3D twins (`modal`, `buckling`, mode-value variants).
- Mounted jobs (read the settings from the retained snapshot):
  - 2D `mounted-state-step`: PCG preconditioner, `tolerance`, `max_iterations`; on completion a relative residual above `residualLimit` fails with `fem2d.pcg-residual-exceeded`.
  - 3D `staged-step/solve-and-recovery-stages`: the same, `fem3d.numerical-pcg-residual-exceeded`.
  - 2D `eigen-stages` and 3D `modal-and-publication-stages`: `SubspaceIterationJob::new(.., eigen_max_iterations).with_tolerance(eigen_tolerance)`. The hard-coded 30, 120 and the default tolerance are gone (3D constants deleted).
- The mounted static solve is always PCG by design; `solver: direct` only selects the factorisation on the cold path.

## Engine additions (sparse)
- `PcgJobConstruction::with_convergence(tolerance, max_iterations)` (defaults `1e-8`, `max(n, 512)` unchanged).
- `PreconditionerKind::pcg()` is public, so the mounted jobs map the document preconditioner without a second table.
- The subspace checkpoint persists the tolerance (24th control word); restore rejects a non-finite or non-positive one. A resumed job keeps its convergence semantics.

## Plane strain
`build_nodes_and_elements` (CST and T6) and the mounted model build (`model-build-job`) take `plane_kind(doc)` instead of the hard-coded `PlaneKind::Stress`. Stress recovery, including `szz`, follows the element kind.

## One mesh-controls conversion per dimension
- Kept `region_mesh_controls` (2D) and `solid_mesh_controls` (3D): they produce the engine's `MeshControls` directly, take the region/solid `meshSize` as base size (a `region`/`solid` size control replaces it) and the 3D one projects through `FemAxis` onto the solid's own footprint within its extrusion range.
- Deleted the `🎛️mesh-controls` modules of 3a (2D and 3D) with their tests and package entries (`mesh_controls`, `MeshControlsInput`, `SizeSourceInput`). No caller was left apart from its own tests.
- Merged the two better parts of the deleted one: load and support points are deduplicated, and a member of zero length (a member along the extrusion axis) becomes a point source instead of a degenerate segment.
- Not honoured, by schema: `mesh.size` (global) never applies, because `FemRegion.meshSize` / `FemSolid.meshSize` are required numbers that always override it.

## Cache invalidation
`FemAnalysisSettings::physics_fingerprint` (3a) already hashes every solver, eigen and formulation field and skips `deformationScale`; the job bridge and the 3D session API key their results by it. Tests pin that each new field changes the fingerprint and `deformationScale` does not.

## Tests
- 2D engine, `component::tests::settings`: conversion; plane strain tip is stiffer than plane stress by the Timoshenko ratio with `E/(1-nu^2)` in bending (within 1 %), `szz = 0` versus `> 0`, also on Tri3; iterative (Jacobi and SSOR) equals direct to 1e-6; `maxIterations = 1` gives `NotConverged`, a loose tolerance `ResidualExceeded`, a tiny `residualLimit` `ResidualExceeded`, a permissive limit succeeds and the loose iterate is measurably off; `eigenMaxIterations = 1` and an unreachable `eigenTolerance` give `EigenNotConverged`; fingerprint; mesh controls (defaults, every size kind, dangling targets, each size control refines the mesh).
- 3D engine, `settings`: the same for the slab (Tet4) and the frame cantilever, plus the footprint projection through `FemAxis`.
- Sparse: `a_restored_job_keeps_the_tolerance_it_was_checkpointed_with` (subspace, 24/24), `pcg_construction_carries_the_named_convergence_into_the_built_job` (pcg).
- 2D session: `mounted_eigen_limits_come_from_the_document_and_unmet_ones_report_the_typed_outcome` (the mounted job ends as the typed `NotConverged` outcome).

## Status and open
