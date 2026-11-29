# FEM 3D solve: peak memory, preconditioner, SciPy cross-check

Native only (private `C:\t\pm`, `-j 3`, detached cargo, deleted afterwards). Rust ships with the coordinator's next publish.

## Result (House, 5628 free DOF, static Dead, PCG tol 1e-8)

| | Before | After |
|---|---|---|
| Peak retained heap | 105.3 MB | 19.4 MB (18 %, 22.2 MB before the triplet release) |
| PCG iterations | 693 (Jacobi) | 266 (symmetric Gauss-Seidel) |
| Solve turns (4 ms slice) | 4 711 | 3 082 (2 968 before the triplet release; +114 turns of pops) |
| Close turns | 199 | 127 |
| Heap guard / turn guard in the law | 128 MB / 6 000 | 24 MB / 3 600 (guards set from these numbers; final constants not rerun, the clock is constant) |

Equality: the free matrix of the symmetric path equals the old path **to the last bit** in the beam-chain law (identical pattern, `worst <= 1e-14` asserted, bit-equal measured on the symmetric element matrices); the House matrix is exactly symmetric (SciPy: asymmetry 0.0). The PCG solution differs from the old Jacobi one **within solver tolerance** (different preconditioner, residual 1e-8): PCG vs SciPy direct solve 9e-10 relative. Reactions are summed in a different order (upper then mirror), so they agree within rounding, not bitwise.

## What held the peak
Reserved capacity of four triplet lists (partition full + free, merged full + free, 24 bytes per entry, all cells of every element, zeros and lower triangle included), allocated up front and held until close. Single-partition merge was a pure copy of each list.

## Changes
- `🧮️analyses/🧩️assembly`: `AssemblyJobConstruction::{new_mounted_symmetric, new_owned_symmetric}`. One partition, only cells with `row <= col` (side(side+1)/2 reserved per element), no free list, no merged copy: at the end of element assembly the partition list is swapped into `merged_full` (O(1), no merge stages). Cells that are zero or lower are skipped inside one call.
- New `🪞️free-expansion`: `FreeExpansion`, a funded, chunked, cancellable stage machine (quoted per unit, 256 units per step) that turns the sorted upper-triangle full CSR into the free-by-free CSR with both triangles, no sort: lower part of each row is gathered while earlier rows are walked, then the row's own upper part.
- `AssemblyCsrBuild::new_free` detects a symmetric assembly: heap-sorts the upper triplets (half as many as before) into a full-order upper CSR, then expands. `visual_full_entry` walks that upper CSR and then its mirror (mirror of a diagonal entry is a structural zero), so 2D and 3D reaction recovery are unchanged.
- PCG: `PcgPreconditioner::{Jacobi (default), SymmetricGaussSeidel}`, two bounded row sweeps (forward `(D+L)y=r`, backward), no extra vector (`ap` remembers diagonal positions), chunked by units, never exceeds its unit budget, checkpoint control slot 25 names the kind, stages 9/10 appended. 3D and 2D mounted solves opt in via `PcgJobConstruction::with_preconditioner`.
- 2D shares the engine: call site `new_mounted_symmetric` in `🔁️mounted-state-step`.

## Laws
- Assembly crate (16 pass): `symmetric_assembly_expands_to_the_free_matrix_of_the_full_assembly`.
- PCG crate: `symmetric_gauss_seidel_pcg_needs_far_fewer_iterations_and_matches_the_scipy_solution` (Poisson 576: Jacobi 94, SGS 41 iterations, SciPy vector `🔺️sgs-poisson`, script `pcg-sgs-vector.py`), `..._checkpoint_control_names_its_preconditioner_in_every_sweep_cut`. Fixture `pcg-wire` stage fault case value 9 -> 11.
- Visual job: `the_house_free_system_displacements_match_scipy_spsolve` against the language-agnostic vector `🏠️house-scipy` (SciPy 1.16.3 `spsolve` of the dumped House system; script `house-scipy-vector.py`, dump via `FEM_DUMP_HOUSE_SYSTEM`), plus the existing demo NumPy oracle displacements. `the_house_example_solves_within_a_turn_and_memory_budget` now 28 MB / 4 000 turns.
- Green: 3D session `fem3d_production_numerical_child_solves_{demo,concrete_forest,house}`, 2D session (28 tests, incl. demo static reaction and axial chain), visual-job House laws.

## Cut 121 of `pcg_job_restore_every_cut_cancels_without_advancing_candidate` (settled)
Cause (probe at the last cuts): the restored job owns 4 068 bytes in total; `PcgJob::close_turn` (rung batching from the 11-27 close work, up to 4 096 rungs per turn under one grant) releases all of it in a single turn under the sub-page grant, because it fits. The law's `held` step assumed nothing is released and its final `released == before` then saw 0 because the probe had already consumed the job. Independent of the new stages (the Jacobi default leaves the state byte-identical; not bisected through git history). Fix keeps the law strict and makes it exact: the probe may release at most its grant, retained plus probe release must equal the held bytes, and probe plus final close must release exactly what was held.

## Triplet release
`CsrTripletBuild` has a `ReleaseEntries` stage after the merge: pops the sorted triplets in batches and releases their pages when the grant covers the release (reports `released_bytes`; skips page release rather than stalling when it does not). Peak 22.2 -> 19.4 MB, so it also lowered the peak (the CSR sort phase overlapped the next stages' backing).

## Final results
Assembly 16/16, PCG 29/29, sparse 12/12, 2D session 28/28, 3D session `fem3d_production_numerical_child_*` 3/3 (demo, Concrete Forest, House), visual job 16/16 (House laws, supersede laws, SciPy vector, eigen-budget supersede, which a peer's close batching fixed meanwhile).

## Not done
Per-node block Jacobi or IC(0): symmetric Gauss-Seidel chosen (no extra storage, 693 -> 266 iterations).
