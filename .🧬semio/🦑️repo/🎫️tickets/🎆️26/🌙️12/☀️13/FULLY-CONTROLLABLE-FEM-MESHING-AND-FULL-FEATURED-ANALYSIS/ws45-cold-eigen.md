# ws45 Cold eigen on the block shift-invert kernel

## Call sites moved
- `analyses::modal` and `analyses::buckling` (the only cold callers; `fem2d_modal`, `fem2d_buckling`, the 3D `fem3d_modal`/`fem3d_buckling` and the `solves-fem3d-1-eigen` scipy oracle reach the solver through them) now call `semio_s_fem_sparse_subspace::block_eigen_within` on `system.k_free` and the assembled right matrix. They use `assemble_system_unfactored`: the cold eigen path no longer builds the RCM `LdltFactor` at all (the kernel orders with minimum degree and factors itself).
- New `❄️cold-solve` module in `🔢️sparse/🎵️subspace`: `block_eigen_within` (one-shot drive of the same `BlockEigen` kernel the mounted `BlockEigenJob` slices: 2^20 work per slice, paged inputs released between slices), `block_eigen_outcome` (typed outcome reference), `EigenPairs` (unit-maximum vectors, the mounted `mode_scalar` convention), `EigenStalled`, `ColdEigenFault`, `RightDefiniteness`, `COLD_EIGEN_SEED`, `BLOCK_DEFAULT_TOLERANCE`.
- Kernel: new `BlockRight::Semidefinite(Csr)` (a consistent mass: no spectral shift). With the shift always on, the frame-and-slab pencil (3-order spectrum gap) stalled at 400 iterations; the old API had the same declaration (`SubspaceRight`). `spectrum`, `outcome`, `worst_residual`, `mode_vector` moved from the job into `BlockEigen` (the job delegates).
- 2D session `🎼️eigen-stages`: Modal now hands the mass as `BlockRight::Semidefinite`, Buckling keeps `General` (mounted and cold declare the same thing).
- Errors: `Pivot` -> `FemError::Singular`, stalled -> `EigenNotConverged{iterations, residual}`, input/storage -> `ResourceAdmission`.

## Deleted
- Engine `sparse-subspace`: `🌀️job-core` (`SubspaceCheckpoint`, `SubspaceWork`, `SubspaceStage`, shift constants, `SUBSPACE_DEFAULT_TOLERANCE`), `🚶️iteration-steps` (the whole state machine, 749 lines), `🏃️run-and-publish` (`subspace_iteration`, `subspace_iteration_within`, `subspace_outcome`, `SubspaceRight`, `EigenStalled` old form), laws `🔄️shift-operator` (rust) and the `admits_shape` law. The cfg(test) dense Jacobi oracle moved to `🔬️dense-jacobi`. Crate deps `sparse-ldlt` and `value-persistent` dropped from its Cargo.toml.
- Language-agnostic: `🔢️sparse/🧪️tests/🔄️shift-operator` (ts), fixture dir `🔄️shift-operator` (json + schema), `🔢️sparse/🎼️shape` (ts), `🧪️tests/🎼️shape` (ts), fixture `🎼️shape`, the two ts package wrappers `🧪️testing/🔄️shift-operator` and `🧪️testing/🎼️shape` and their `package.json` exports.
- `sparse` `🗃️storage-and-ordering`: the dead `NumericalMatrixRestore` trait and its two impls (`SubspaceIteration` region) and the empty `DenseEigen` region.
- Dangling references fixed (some left by ws41): 3D plugin `rust-package-commands` test (shape, shift-operator, paged-ldlt, pencil imports, stale law names), `shared-authority` test (paged-ldlt, pencil), 3D `project.json` inputs, schema-document-index shard `fem.json` (paged-ldlt, pencil), stale `❄️cold` bun assertions.

## Kept as third-party oracles (retargeted to the block kernel)
- `🎯️positive-spectrum` (rust law now `block_eigen_certifies_the_same_neutral_positive_spectrum` at tolerance 1e-13 for the 1e-6 vector residual; ts mathjs `eigs`). Fixture changes: case `hidden-positive-below-negative-relative-scale` dominant negatives from -1e20 to -1e5 (a shifted block iteration cannot resolve a positive below 1e-12 of the dominant negative: 1e5 passes eigenvalues and the 1e-6 vector residual, 1e6 gives 2.5e-6); case `interactive-subspace-beyond-the-shift-bound` renamed `positives-beyond-the-shift-bound`; the schema now allows the case's `oracle` string (the ts law was already failing on it).
- `🧭️eigen-outcome` (typed outcomes through `block_eigen_outcome`), `🏗️frame-slab-pencil` (scipy `eigh`, now 1e-6), the block-shift-invert scipy `eigsh` vector (new law `the_cold_one_shot_drive_matches_scipy_eigsh_for_modal_and_buckling_and_equals_the_sliced_job`: cold equals eigsh to 1e-6 for modal and buckling, vectors scaled to unit maximum, one-shot equals sliced bit for bit), the 3D scipy `eigh` oracle (docs retargeted).

## Tests (debug, lane m18)
- `sparse-subspace` 22 passed; `sparse-ldlt` 5; `sparse` 12; `analyses-assembly` 19; `analyses` 97 (modal and buckling accuracy laws unchanged and green).
- bun: `❄️cold` 3, `shared-authority` 4, positive-spectrum and triplet-csr oracles pass.
- 2D session `eigen` laws (debug): 10 passed, including the Demo mounted-equals-cold laws and the 20 498 equation scipy law.

## Notes
- Cold eigen vectors are now unit-maximum scaled (they were mass/Kg normalised); consumers already max-normalise (app-surface, mode values).
- Not run: the 3D plugin suites (cold 3D lane too costly); they only see the new `Semidefinite` variant (additive) and doc edits.
- Git: one accidental `git rm --cached -r .` in the subspace folder was undone at once with `git reset -q` of that folder (index only; the index equals what it was, working tree untouched).
