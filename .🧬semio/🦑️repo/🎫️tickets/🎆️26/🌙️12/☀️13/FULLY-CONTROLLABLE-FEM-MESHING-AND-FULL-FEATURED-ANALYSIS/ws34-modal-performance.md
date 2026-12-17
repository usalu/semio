# ws34 House Modal and Buckling performance

## Profile before (native release, 100 000 fuel per turn, `ws34_house_eigen_stage_profile`)
House modal, 65 073 equations. Turns / wall ms / Source copy KiB per stage:

| stage | turns | ms | copy KiB |
|---|---|---|---|
| PrepareAssembly | 1 240 | 54 994 | 18 539 |
| Assembly | 203 | 1 474 | 0 |
| BuildCsr | 8 225 | 30 139 | 38 298 |
| PreparePcg | 7 142 | 31 355 | 3 934 |
| Pcg | 24 917 | 27 906 | 0 |
| PrepareModal | 40 465 | 300 653 | 6 653 114 (6.5 GiB) |
| Envelope | fault `fem3d.numerical-modal-storage` | | |

Total 86 417 turns, 6.5 GiB copy, then the job faults: it never reaches LDLT or the subspace iteration.

## Answer to the coordinator question (stiffness/mass build vs preconditioner)
PreparePcg is NOT the stiffness or mass build: it is 7 142 turns and 3.9 MiB, identical in Static, so the 16 000-turn "still in PreparePcg" native measurement was a different turn count/fuel, not the modal cost. The assembly cost (PrepareAssembly 1 240, BuildCsr 8 225) is the ws35 agent's and untouched here. The modal-specific cost is PrepareModal.

## Root causes (measured)
1. PrepareModal (`SymmetricPencilConstruction::admit`, sparse `🗃️storage-and-ordering`): every scalar step charges `2*size_of::<Self>() + bytes` of copy (about 3 KiB) for each of the 2.26 M stiffness entries: 6.5 GiB, three times the 2 GiB tenure. The 1 MiB per-turn copy grant covers ~56 steps, hence 40 k turns.
2. Turn spin: when the grant is exhausted a step returns `Ok(false)` without progress and `Fem3dNumericalChild::step` repeats it up to 65 536 times per turn (300 s wall of which almost all is idle spinning).
3. Envelope: the House stiffness in mesh order has an LDLT envelope of 253 819 512 entries (RCM: 103 741 391 = 1.6 GiB). The eigen budget admits ~31 M. The direct factor with the skyline layout cannot hold the House at all. SciPy SuperLU with minimum-degree ordering on the same matrix (dumped from the law) has nnz(L)=8 656 307, 14x smaller than RCM.
4. Even if it fitted, the paged LDLT job and the subspace job spend one framework unit per scalar multiply-add (3.5 Gflop factor, 156 Mflop per iteration), about 100 k turns.

## Fix
1. `SymmetricPencilConstruction::admit` (sparse `🗃️storage-and-ordering`) no longer charges two struct sizes per scalar; the whole-struct transfers charge them explicitly. The 2D plugin and the engine keep using that construction.
2. New block shift-invert eigen solver in `sparse-subspace` (`🌬️block-shift-invert`), used by the 3D plugin for Modal and Buckling instead of pencil construction + paged `LdltJob` + paged `SubspaceIterationJob`:
   - `🪢️minimum-degree`: approximate minimum degree ordering over a quotient graph (AMD external degree bound, element absorption, O(1) degree buckets), sliced by work budget.
   - `🧱️ordered-ldl`: elimination tree and exact column counts (so the storage admission uses the true fill instead of the skyline envelope), up-looking numeric `LDLᵀ` row by row, interleaved block solve (`L` streamed once for all columns).
   - `🧮️dense-block`: Jacobi eigensolver, Cholesky, row-wise block products.
   - `BlockEigen` (kernel, no framework types): gather the paged inputs, order, permute, symbolic, numeric, shift estimate (24 power steps, same margins as before, only for an indefinite right matrix), block iteration with Rayleigh-Ritz in the K inner product, convergence on the relative K-norm residual and on the change of every wanted Ritz value, typed outcomes (`Solved`, `NoLoad`, `TensionDominated`, `NotConverged`, `BeyondAvailable`).
   - `BlockEigenJob` (host turn): fuel is paid in proportion to the multiply-adds run (8 per fuel), paged inputs are released under the turn's release grant, faults map to the existing `fem3d.numerical-modal-*` codes.
3. 3D plugin `🎞️visual-job`: Modal and Buckling hand the stiffness and the mass or `-Kg` to the job; stages `PrepareModal` (gather, order, symbolic), `Ldlt` (numeric) and `Subspace` (shift, iteration) now map to its phases; stages `BeginLdlt`, `Envelope`, `BeginSubspace` and the pencil, LDLT and mass fields and close lanes are gone (close ladder renumbered).

## Profile after (native release, House modal)
| stage | turns | ms | copy KiB |
|---|---|---|---|
| (static pipeline, unchanged, ws35 and PCG) | 45 951 | | 66 585 072 B total |
| PrepareModal (gather, release of paged inputs, order, symbolic) | 139 | 1 380 | 0 |
| Ldlt (numeric, 8.7 M factor entries) | 1 719 | 3 643 | 0 |
| Subspace (shift if needed, block iteration, 9 columns) | 1 716 | 955 | 0 |
| ReadModeScalar | 2 | 7 | 0 |

Modal total 49 527 turns (was 86 417 and a fault), 63.5 MiB copy (was 6.5 GiB; 3.1 % of the 2 GiB tenure), 213 close turns, 263 MiB peak heap. First House eigenvalue 18 716.0002 (omega 136.8 rad/s). The eigen part is 3 574 turns, about 6 s native. The remaining 46 k turns are the static assembly, CSR and PCG a modal request still runs before the eigen job; skipping the PCG iterations for modal requests (about 32 k turns) would change which static fields a modal result publishes, so it is left as a follow-up decision.

Demo (law `the_demo_modal_and_buckling...`): modal 164 to 170 turns (was 11 325 to 12 459), buckling 1 309 to 1 312 (was 15 517 to 16 460; 1 139 of them are the geometric stiffness assembly `SecondaryAssembly`, ws35 territory). Unloaded demo 1 237 (was 9 474).

## Buckling on the House
The block job handles the indefinite `-Kg` right matrix (law and scipy check below). House buckling is bounded before the eigen job by the geometric stiffness assembly (`SecondaryAssembly`, the same assembly that takes 1 139 turns on the tiny demo, and whose close takes 11 021 turns deep in it); that assembly was not profiled to completion (it ran more than 30 CPU minutes in the browser-sized configuration) and is left to ws35 (linear assembly). No House buckling law is added for that reason.

## Accuracy: scipy cross-check
Language-agnostic vector `🔢️sparse/🧪️tests/🧫️fixtures/🌬️block-shift-invert/🔣️.json`, generated by `🐍️scipy.py` (SciPy 1.18.1, NumPy 2.5.4): 9x9x7 grid stiffness (567 equations, repeated cube eigenvalues), seeded positive diagonal mass and seeded indefinite sparse right matrix, six wanted pairs.
- modal: six smallest eigenvalues equal `eigsh(K, M, sigma=0)` to 1e-6 relative (law `modal_eigenvalues_match_scipy_eigsh_and_the_fill_is_close_to_superlu`);
- buckling: six smallest positive eigenvalues equal `eigsh(B, M=K, which="LA")` inverted to 1e-6 relative (law `buckling_eigenvalues_of_an_indefinite_right_matrix_match_scipy_eigsh`);
- ordering: factor entries below 1.6 times SuperLU `MMD_AT_PLUS_A` fill on the same K (12 629 in the vector); on the House stiffness SuperLU gets 8.66 M, RCM envelope 103.7 M, mesh-order envelope 253.8 M;
- the existing oracles still hold on the new job: Euler column vector, cantilever closed form, demo buckling factors vs `scipy.linalg.eigh`.

## Files
- engine: `🔢️sparse/🗃️storage-and-ordering/🦀️.rs` (admit); `🔢️sparse/🎵️subspace/🦀️.rs` (module wiring); new `🔢️sparse/🎵️subspace/🌬️block-shift-invert/{🦀️.rs,🪢️minimum-degree,🧱️ordered-ldl,🧮️dense-block,🎟️turn}`; tests `🎵️subspace/🧪️tests/🌬️block-shift-invert/🦀️.rs` and fixture dir `🔢️sparse/🧪️tests/🧫️fixtures/🌬️block-shift-invert`.
- 3D plugin `🎞️visual-job`: `🦀️.rs`, `🧱️model-step`, `🧮️solver-view`, `🧾️contract`, `🪜️solve-step/🍓️staged-step/{🦀️.rs,🎼️modal-and-publication-stages}`, `🪜️solve-step/🥦️close-ladder`; `🦀️.rs` of the session crate (imports); tests `⏱️settle` (profile test, House modal law), `⏱️eigen-budget` (budgets, midpoints), `🎵️modal-buckling`, `🔬️unit` (renamed job).
- scripts in this ticket: `ws34-ct.sh`, `ws34-engine.sh`, `ws34-suites.sh`, `ws34-integrate.py`, `ws34-modal-stages.py`, `ws34-ladder.py`.

## Limits and notes
- The factor, blocks and ordering workspace are plain `Vec`s (like the mesher's), not receipted paged owners: only the release of the paged inputs is receipted. Admission is by the exact fill (`MOUNTED_EIGEN_OWNER_BYTES`), refused with `fem3d.numerical-modal-storage`.
- No growth of the block when it does not converge (the old job doubled it up to a ceiling); a non-converging solve ends `NotConverged` after `eigen_max_iterations`.
- The old paged `LdltJob`, `SubspaceIterationJob` and `EnvelopeScan` remain for the 2D plugin and the engine laws.

## Direct versus PCG for Static (coordinator request) - evaluated, not implemented
Measured on the House (65 073 equations, native release, same constant clock), from the profile above:

| route | turns | wall |
|---|---|---|
| PCG (PreparePcg + Pcg, SSOR/Jacobi per settings) | 7 142 + 24 917 = 32 059 | 40 s + 40 s |
| direct (minimum degree + `LDLᵀ` of 8.66 M factor entries, the Ldlt phase) | 139 (gather, order, symbolic) + 1 719 = 1 858, plus one block solve of about 2 * 8.7 M multiply-adds (about 2 turns) | 1.4 s + 3.6 s |

So on the House the direct route is about 17 times fewer turns and 16 times less wall time than PCG, and it removes the iteration-count growth with element count that ws35 measured (PCG turns per element grow 4x between 1k and 16k elements, the factor grows as n^(4/3)). The Demo is below the turn noise either way (Pcg 27 + PreparePcg 64 turns against Ldlt 1 and PrepareModal 1 turn). Recommendation from the numbers: direct should be the default, PCG the selectable fallback where the exact fill does not fit `MOUNTED_EIGEN_OWNER_BYTES` (the kernel already refuses with `fem3d.numerical-modal-storage` after the symbolic phase, before allocating the factor).

Not done here, because it is a larger change than this ticket's Modal and Buckling fix and the suites were still running: the settings already carry `SolverKind::Direct | Pcg` (`solver-settings`, default Direct, ignored by the mounted 3D child, which always builds `PcgJob`); the missing piece is a `DirectSolveJob` that reuses `MinimumDegree`, `OrderedLdl::solve` with the assembled right-hand side and exposes what `PcgJob` exposes to the later stages (`visual_scalar`, `visual_progress`, `take_completed_matrix` for the reactions, the buckling reference displacement and the eigen job), plus the en/de labels and schema entry of the setting in the 3D solver settings panel, and the re-derived House static budgets (69 000 solve turns, 2 020 close turns, expected a few thousand once PreparePcg and Pcg disappear: the remaining 8 225 BuildCsr and 1 240 PrepareAssembly turns are ws35's). The kernel pieces it needs are in place and tested against SciPy.

## Test counts
Engine (debug): `semio-s-fem-sparse-subspace` 28 passed (24 existing + 4 new block shift-invert laws), `semio-s-fem-sparse` 14, `semio-s-fem-sparse-ldlt` 11, all green.
3D plugin (release): `editor-visual-job` 63 passed, 1 ignored (the `ws34_house_eigen_stage_profile` measurement; includes the new House modal law, the re-measured demo budgets and the renumbered close-lane vector), `editor-session` 35 passed, `editor` 289 passed (11 unit, 128 app, 141 app-2, 6 live-cleanup, 3 pane smoke).
The `numerical-close` fixture lanes were renumbered by -3 from lane 10 on (three lanes left the ladder).
The 2D plugin and `analyses` crates were not rebuilt; they only see the `admit` copy-accounting change (less copy demanded per scalar).
