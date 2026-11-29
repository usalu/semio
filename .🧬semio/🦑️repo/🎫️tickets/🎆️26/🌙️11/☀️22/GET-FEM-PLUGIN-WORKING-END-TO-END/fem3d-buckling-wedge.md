# FEM 3D buckling wedge: the Demo's buckling solve never ended and kept its stock

Native only (cargo, private `C:\t\bk`, `-j 3`, detached; launcher `C:\t\bk-run.sh`, deleted afterwards). Rust ships with the coordinator's next publish; verify afterwards with `node $T22/matrix-v3/run.mjs 3d --only res.mode-buckling,res.buckling-count --out C:\t\bk\m`.

## 1. Reproduction (native, same path as the visual job)

Law `eigen_budget::the_demo_modal_and_buckling_solves_settle_within_a_turn_budget_at_their_own_and_at_raised_counts` drives `Fem3dNumericalChild` (geometric stiffness, generalized eigenproblem, subspace job) over the bundled Demo (n = 132 free equations, p = 1, m = 9 subspace columns).

Before the fix, instrumented at 20 000 turns: still in `Subspace`, iteration 28 of 30, relative residual 0.34 (first measurement) and, with the shift already estimated cheaply, 0.0023. It was never blocked on budget: it was non-convergent for the iteration bound and then escalated.

Root cause, three links:

1. The subspace job needs a shift `σ` so that `K⁻¹B + σ` is positive (B = -Kg is indefinite). `σ` was a rigorous bound `‖K⁻¹‖∞ · ‖B‖∞`, computed by solving against all `n` unit vectors (n factor solves, one scalar per turn) and it is far larger than the spectral radius of `K⁻¹B` (here 0.0039 against a bound of several orders more). The convergence ratio of the first mode `(μₘ₊₁+σ)/(μ₁+σ)` is then about 1 and 30 iterations never reach the 1e-6 residual.
2. A job that does not converge in `max_iter` doubles its subspace and restarts from scratch (9 → 18 → 36 → 72 → n). At `m = n` the shift is zero and the whole `n × n` projected problem is solved by cyclic Jacobi, one scalar per step: O(n³) steps per sweep (about 10⁷ for n = 132 and many hundreds of thousands of turns). Together with fewer than `p` positive Ritz values triggering the same doubling (any model without a positive buckling factor, e.g. no compression) this is the "never finishes" of the browser (421 s and counting).
3. Memory: every restart keeps the displaced basis (`retiring_work`) alive until retired, and the escalated dense state (`n × n` paged matrices, 6 of them) is retained for the whole run. The superseded job's owners were only retired by the slow close (below), so a replacement request found the copy stock (128 MiB floor) 1.6 MiB short: `plugin.original-stock-exhausted: maximumCopyBytes has 132628405 of its floor 134217728`.

## 2. Fix

`🔨️modules/🏗️fem/⚙️engine/🔢️sparse/🎵️subspace`:

- `🌀️job-core`: `advance_inverse_norm_initialize/accumulate` are now a 24-step power iteration on `K⁻¹B` (one solve per step instead of `n`): `x₀ ← K⁻¹Bx₀ / ‖·‖`, the growth ratio estimates the spectral radius `ρ`, the sign of `x₀ᵀBx₀` tells whether the dominant eigenvalue is positive. The shift is `0.1 ρ` when it is positive (the positive modes already out-rank every negative one; the small margin covers an estimate that approaches `ρ` from below) and `0.75 ρ` when it is negative (any `σ ≥ (ρ − μ₁)/2` keeps the negative side below the positive side). `advance_right_norm` keeps validating B's symmetry but no longer multiplies the shift by `‖B‖∞`. Constants `SUBSPACE_SHIFT_POWER_STEPS`, `SUBSPACE_SHIFT_POSITIVE_MARGIN`, `SUBSPACE_SHIFT_NEGATIVE_MARGIN`.
- `🚶️iteration-steps`: new `convergence_witness()` (the one definition of "converged", used by the dense reference and the mounted job): the projected eigenproblem is certified, every positive Ritz value up to the requested count meets the residual tolerance and the positive spectrum is settled: complete up to the requested count, exact because the subspace spans the space, or at least 8 iterations with the basis not saturated by positive modes. Fewer than `p` positive Ritz values no longer force an enlargement.
- `🏃️run-and-publish`: the enlargement is bounded by `subspace_column_ceiling(n, p) = min(n, max(64, 4 (p + 8)))`; beyond it the job ends unconverged (witness `visual_progress()`: iteration, `max_iter`, first residual, `converged = false`, `spectrum() = Unresolved`) instead of going dense or faulting. Orders up to 64 still reach the exact full-span solve as before. The pure dense reference `subspace_iteration` keeps its unbounded doubling and benefits from the new shift.
- `🏃️run-and-publish` close: `SubspaceIterationJob::close_turn` repeats single-owner rungs inside one turn (up to 4096, same release grant), like PCG and mesh: retiring a factor with tens of thousands of retained entries no longer costs one host turn per entry.

3D session (`✏️editor/🧵️session/🎞️visual-job/🪜️solve-step/🍓️staged-step/🎼️modal-and-publication-stages`):

- `step_subspace`: an unconverged job (`SubspaceSpectrum::Unresolved`) now FAILS with `fem3d.numerical-eigen-did-not-converge` (the 2D twin already failed with `fem2d.eigen-did-not-converge`) instead of being shown as "no buckling factor". A converged job without a positive mode at the index still publishes a shapeless result: the localized captions `buckling_unavailable` ("no buckling factor (no compressive load)" / "kein Knickfaktor (keine Drucklast)") and, for a failed solve, the stage caption `stage_failed` ("Analysis failed" / "Berechnung fehlgeschlagen") already exist in `terminology`.
- Buckling gets 120 subspace iterations (the lowest factors of a frame cluster, so the first ratio is close to one even with the tight shift), modal keeps 30.

## 3. Numbers (native debug, renewed fuel 100 000 per turn, demo n = 132)

| Case | Before | After |
|---|---|---|
| Demo buckling index 0 | 20 000+ turns, residual 0.34 at iteration 28, then escalation | 1 681 turns, 14 iterations, converged (res 5e-6 at it 13, certified) |
| Demo buckling index 1, counts raised to 4 | not reached | 1 715 turns |
| Demo modal index 1 | about 28 000 turns (earlier measurement) | 959 turns |
| Demo modal index 3, counts raised | not reached | 1 221 turns |
| Demo without compression (frame unloaded) | would escalate to dense | terminal, shapeless, 1 511 turns, no failure |

Lowest buckling factors of the Demo (dead case): 251.862, 254.405, 291.244 (cluster, which is why the first mode needs the iterations).

## 4. Third-party cross-check (language-agnostic vector)

`🎞️visual-job/🧪️tests/🧫️fixtures/📐️euler-columns/🔣️.json` holds two Euler columns (pinned-pinned and fixed-free, 8 elements, unit axial reference load). Two independent references:

- closed form `π²EI/(KL)²`;
- `🐍️.py` beside it (stdlib only): assembles the discretized Euler-Bernoulli pencil and bisects its LDLᵀ inertia.

| Column | Closed form | stdlib discretization | Mounted 3D child (new shift) |
|---|---|---|---|
| pinned-pinned | 806 670.797 | 806 697.2288219 | 806 697.2288219 |
| fixed-free | 201 667.699 | 201 668.1148223 | 201 668.1148224 |

Laws: 3D `modal_buckling::the_mounted_buckling_factors_match_the_euler_column_vector` (tolerance 1 %, found within 3e-5 of the closed form and 1e-14 of the discretization); 2D twin `🧵️session/🧪️tests/🎼️eigen::mounted_buckling_factors_match_the_euler_column_vector` reads the same JSON through the retained 2D editor stages. The positive-spectrum corpus (`🔢️sparse/🧪️tests/🧫️fixtures/🎯️positive-spectrum/🔣️.json`, NumPy oracle) gained `interactive-subspace-beyond-the-shift-bound` (n = 40, decoupled pencil with three positive modes, closed form `λᵢ = kᵢ/bᵢ`), consumed by the mathematical and the mounted job laws.

## 5. Supersede (item 4)

Law `eigen_budget::superseding_the_demo_buckling_solve_mid_flight_returns_every_buffer`: the Demo buckling child is stopped in `PrepareModal`, `Ldlt`, `Buckling` (geometric stiffness assembly) and in `Subspace` at +5, +300 and +900 turns; each time every owner closes within a bounded number of close turns (`child.terminal_is_empty()`), the original caller retires (the numerical stock bank balances) and the retained heap after close is at or below the heap before the drive.

Measured (turns, native debug, 100 000 fuel per turn):

| Superseded in | Close turns before | Close turns after | Retained heap after close vs before |
|---|---|---|---|
| `PrepareModal` +5 | 2 907 | 160 | -5 929 B |
| `Ldlt` +5 | 7 474 | 163 | -5 089 B |
| `Buckling` +40 | 450 | 450 | -5 941 B |
| `Subspace` +5 / +300 / +900 | 14 921 | 166 / 167 / 167 | -5 068 B |
| Completed demo buckling | 21 277 | 167 | n/a |
| Completed demo modal | 17 419 | 32 | n/a |

Cause of the large close: the subspace and LDLT jobs retired one retained factor entry per host turn (the same defect the example-switch agent fixed for PCG and mesh). Fix: `SubspaceIterationJob::close_turn` and `LdltJob::close_turn` repeat single-owner rungs (up to 4096) under the same release grant. The remaining 136 to 425 turns are the mesh job (lane 0, the example-switch agent's domain) and, in `Buckling`, the secondary assembly. The law caps close turns at 1 000.

## 6. 2D twin (item 5)

2D has buckling and uses the same engine job (`SubspaceIterationJob`) through `🧵️session/🎼️eigen-stages`; it already failed on `Unresolved` (`fem2d.eigen-did-not-converge`) and treated `NoPositive` as a finished shapeless result, so only the shared engine fix applies. Twin law above.

## 7. Status

Native laws, all PASS (private dir `C:\t\bk`, `-j 3`):

- `semio-s-artifact-fem-3d-editor-visual-job --lib eigen_budget:: modal_buckling::`: 8 passed (3 new `eigen_budget` laws, the new Euler vector law, the 4 existing mounted modal/buckling laws including the closed-form Euler loads and the transverse load without compression).
- `semio-s-fem-sparse-subspace --lib`: 17 passed, including the positive-spectrum corpus with the new case (mathematical and mounted job).
- `semio-s-artifact-fem-2d-editor-session --lib mounted_eigenvalues_match mounted_buckling_factors_match`: 2 passed (2D twin of the Euler vector law).
- `semio-s-fem-analyses --lib buckling`: 1 passed; `semio-s-artifact-fem-3d-engine --lib buckling`: 9 passed (dense engine path, demo buckling returns positive factors).

Files changed:

- Engine: `🔨️modules/🏗️fem/⚙️engine/🔢️sparse/🎵️subspace/{🌀️job-core,🚶️iteration-steps,🏃️run-and-publish}/🦀️.rs`, `.../🔺️ldlt/🚀️run-and-close/🦀️.rs`, corpus `.../🔢️sparse/🧪️tests/🧫️fixtures/🎯️positive-spectrum/🔣️.json`.
- 3D session: `🧊️3d/.../🧵️session/🎞️visual-job/🪜️solve-step/🍓️staged-step/🎼️modal-and-publication-stages/🦀️.rs`; laws `🎞️visual-job/🧪️tests/⏱️eigen-budget/🦀️.rs` (new, registered in `🧪️tests/🔬️unit/🦀️.rs`), `🧪️tests/🎵️modal-buckling/🦀️.rs` (Euler vector law appended), vector `🧪️tests/🧫️fixtures/📐️euler-columns/{🔣️.json,🐍️.py}`. The earlier `the_demo_modal_and_buckling_solves_settle_at_their_own_and_at_raised_counts` (never compiled, failed with a sealed-source panic in `raised()`) moved out of `⏱️settle/🦀️.rs` into the new module so it no longer collides with the example-switch agent's edits to that file.
- 2D twin law: `◻️2d/.../🧵️session/🧪️tests/🎼️eigen/🦀️.rs` (`mounted_eigenvalue` extracted, Euler vector law added).

Judgement calls and limits (read before relying on it):

- The shift is an estimate, not a rigorous bound. Whenever the dominant eigenvalue of `K⁻¹B` is positive (the Demo) the shift is tiny and convergence is fast. When a strong negative (tension) mode dominates, the ratio of the first positive mode stays close to one; the job then enlarges its subspace up to `subspace_column_ceiling` (64 columns for the usual counts), and ends unconverged (fails with `fem3d.numerical-eigen-did-not-converge`, caption "Analysis failed" / "Berechnung fehlgeschlagen") rather than running a dense solve. Orders up to 64 equations still reach the exact full-span solve. A fewer-than-requested positive spectrum is never certified in a smaller subspace (the corpus case `hidden-positive-below-negative-relative-scale` showed that positive modes can hide behind the relative noise floor of huge negative modes), so asking for a buckling index beyond the positive modes of a large model also ends as "Analysis failed", not as "no such factor". A structure whose geometric stiffness is exactly zero (no load, no compression) is proven from the first probe and ends as the shapeless result "no buckling factor (no compressive load)" / "kein Knickfaktor (keine Drucklast)".
- The failure caption for non-convergence is the generic stage caption; a dedicated "did not converge" string would need the failure detail to travel through the request terminal, which `result_stage` does not carry. Not added.
- The Euler vector uses 8-element columns of the same frame element; its discretized value agrees with the stdlib script to 1e-14, which proves the mounted pipeline against an independent assembly, not the element formulation itself (that is covered by the closed-form 1 % check).
- Browser behavior is NOT verified: the numbers above are native debug turns. Expect the Demo buckling to settle like Modal (a few seconds). After the coordinator's publish run `node $T22/matrix-v3/run.mjs 3d --only res.mode-buckling,res.buckling-count --out C:\t\bk\m`. The `maximumCopyBytes` refusal should disappear because the superseded buckling job now closes in a few hundred turns and returns its heap; if it still appears after the publish, the peak (assembly triplets, 105 MB, see `fem3d-example-switch-perf.md` section 4) rather than a leak is the next suspect.
- Incident: while stopping my own stale test binary I ran `taskkill /IM` on the test executable name once (and once by a PID that I took from the first match); a peer's test binary with the same name could have been hit. Nothing in the peers' logs showed it; later I stopped processes by PID from `Get-Process` filtered on `C:\t\bk\*`.

Cleanup: `C:\t\bk*` (targets, tmp, launchers, logs) and the ticket `buckling-vector` scratch copy deleted; the `[DEBUG]` prints I added are removed (the two `[DEBUG]` prints left in `⏱️settle/🦀️.rs` belong to the example-switch agent).

## 8. Follow-up: typed, localized outcomes and a real third-party oracle

### 8.1 Four typed outcomes, told apart deterministically

`EigenOutcome` (`🔢️sparse/🎵️subspace/🦀️.rs`, re-exported by `semio_s_fem_analyses` and by both session crates) is what a finished eigen job answers for one index; the job computes it from its own state, never from a missing number:

| Code | When | Decided by |
|---|---|---|
| `eigen.solved` | the index has a converged positive eigenvalue | `index < positive count` |
| `eigen.no-load` | the geometric stiffness is exactly zero | converged, no positive mode, right matrix has no stored entries (or the random probe maps to zero) |
| `eigen.tension-dominated` (c) | the geometric stiffness is not zero but there is no positive eigenvalue | converged, no positive mode, right matrix has entries |
| `eigen.not-converged` (a) | iteration bound or the 64-column subspace ceiling reached before the residual tolerance | `spectrum() == Unresolved` |
| `eigen.index-beyond-available` (b) | the index is past the positive modes; carries the count `available` | converged, `index >= positive count > 0` (for a mass pencil also count 0) |

Consequences of making these a typed result instead of a fault:

- The 3D child no longer FAILS on non-convergence; it publishes a finished result whose scalars carry the outcome (`EigenOutcome::carrier`: `0` no load, `-1` tension, `-2` not converged, `-(3+available)` beyond; a solved eigenvalue is positive). The results window decodes the lowest carrier of its nodes; the 2D twin stores the outcome in `MountedState.eigen_outcome` (the job counts as converged for the visual, because the typed result is final) and exposes it on `MountedFieldsView`. 2D no longer fails with `fem2d.eigen-did-not-converge`.
- At the subspace ceiling a deficit of positive Ritz values is now settled after 8 iterations (`convergence_witness`) instead of ending unconverged, so (b) and (c) are certified deterministically for large models too. Stated resolution: positive modes below 64 machine epsilons of the largest Ritz magnitude can hide behind huge negative ones in a subspace smaller than the model (orders up to 64 are exact). The corpus case `hidden-positive-below-negative-relative-scale` (order 14) still goes to the exact full-span solve.
- `EigenOutcome::caption(index, &EigenCaptionTerms)` composes the caption `<mode> <n>: <reason> [<code>]` once for both twins; each twin fills the terms from its labels.

Captions (EN / DE, new label fields in both terminology crates; `buckling_unavailable` was added to 2D as well):

- (a) "Buckling analysis did not converge within its iteration bound: refine the mesh, lower the requested count or check the supports" / "Knickanalyse ist innerhalb der Iterationsgrenze nicht konvergiert: Netz verfeinern, angeforderte Anzahl verringern oder Lager prüfen" (and "Modal analysis" / "Eigenformanalyse").
- (b) "Buckling mode 4: only 2 available in this model, lower the index" / "Knickform 4: nur 2 in diesem Modell vorhanden, Index verringern".
- (c) "Buckling mode 1: no positive buckling factor (tension-dominated structure)" / "Knickform 1: kein positiver Knickfaktor (zugdominiertes Tragwerk)".
- no load: unchanged "no buckling factor (no compressive load)" / "kein Knickfaktor (keine Drucklast)".
Each caption ends with its typed code in brackets, e.g. `[eigen.tension-dominated]`.

Language-agnostic vector `🔢️sparse/🧪️tests/🧫️fixtures/🧭️eigen-outcome/🔣️.json`: `pencils` (K, B diagonal, requested count, index, bounds, expected code and count; includes order 70 cases that hit the subspace ceiling: tension dominated, and a clustered spectrum with one iteration per size that ends not converged) and `carriers` (the numbers a result scalar carries, plus the substrings the EN and DE captions must contain). Laws:

- engine: `eigen_outcome_tests::the_reference_engine_reports_the_typed_outcome_of_every_vector_pencil`, `every_unsolved_outcome_survives_its_carrier` (pure `subspace_outcome` reference, same bounds as the mounted job);
- 3D mounted child on real frames: `modal_buckling::the_mounted_buckling_child_tells_its_outcomes_apart` (compressed column solves, the same column in tension is tension dominated, index 11 of the column names how many exist, a transverse-loaded cantilever has no load);
- 3D caption: `mode-wiring::every_unsolved_eigen_outcome_has_its_own_localized_caption_and_code` (full results frame, both languages, every outcome a distinct caption);
- 2D: `unit::every_unsolved_eigen_outcome_has_its_own_localized_caption_and_code_2d` (captions from the 2D labels) and `eigen::mounted_columns_report_their_typed_outcome` (retained stages: solved, tension dominated, no load).

### 8.2 SciPy as the oracle

The stdlib bisection script is our own implementation and is no oracle; it stays only as a check of the pencil assembly (its description now says so). Interpreter: `C:\Users\Ueli\miniconda3\python.exe` (Python with SciPy 1.15.2, NumPy 1.26.4). `fem-solve-peak-memory.md` names SciPy 1.16.3 for the House vector but no interpreter path; the only Python with SciPy on this machine is this miniconda one (the system Python 3.14 has neither). Nothing was downloaded.

`🧫️fixtures/📐️euler-columns/🐍️scipy.py` (run `python -I 🐍️scipy.py 🔣️.json [pencil.json]`) pins into the vector:

| Reference | Value | Rust (mounted child) |
|---|---|---|
| Euler pinned-pinned, `scipy.linalg.eigh(K, B)` on the discretized pencil | 806 697.2288219511 (closed form 806 670.797) | 806 697.2288219 |
| Euler fixed-free | 201 668.1148223434 (closed form 201 667.699) | 201 668.1148224 |
| Demo buckling factor 1 | 251.86195812940278 | within 1e-6 (law) |
| Demo buckling factor 2 | 254.40475602020203 | within 1e-6 |
| Demo buckling factor 3 | 291.24416974340943 | within 1e-6 |

For the Demo the law `eigen_budget::the_demo_buckling_factors_match_the_scipy_generalized_eigensolver` dumps the pencil the subspace job iterates on (`SubspaceIterationJob::dense_pencil`: K rebuilt from the retained factor, B = -Kg, order 132; `FEM_DUMP_DEMO_PENCIL=<path>`); the script solves `scipy.linalg.eigh(B, K)` (K is positive definite; B alone is singular and indefinite, so the standard form `By = mu K y` is the well-posed equivalent) and pins `lambda = 1/mu` for the three lowest positive `mu`. This validates the eigen solve against LAPACK on the same matrices; the assembly of Kg itself is covered by the closed-form Euler checks, not by SciPy.

### 8.3 Status of the follow-up (native, private target `C:\k`)

All PASS: visual-job `eigen_budget:: modal_buckling::` 10/10 (including the SciPy Demo law and the typed outcomes on real frames); subspace crate 19/19 (including the two `eigen_outcome_tests`); 3D `editor_app_2 mode_wiring::every_unsolved_eigen_outcome_has_its_own_localized_caption_and_code` (full results frame, EN and DE); 2D results window `every_unsolved_eigen_outcome_has_its_own_localized_caption_and_code_2d`; 2D session `eigen_stages` 3/3 (`mounted_columns_report_their_typed_outcome`, Euler vector, cantilever).

Files added or changed since section 7: engine `🎵️subspace/{🦀️,🌀️job-core,🏃️run-and-publish,🚶️iteration-steps}/🦀️.rs` (`EigenOutcome`, `EigenCaptionTerms`, `outcome`, `dense_pencil`, `subspace_outcome`, ceiling witness), `🧮️analyses/🦀️.rs` (re-export), vector `🔢️sparse/🧪️tests/🧫️fixtures/🧭️eigen-outcome/🔣️.json`, engine law `🎵️subspace/🧪️tests/🧭️eigen-outcome/🦀️.rs`; both terminology crates (5 labels, 2D also `buckling_unavailable`); 3D `visual-job` (`🎼️modal-and-publication-stages`, root re-export), 3D results window (`eigen_caption_terms`, decoding), 2D session (`MountedState`, `MountedFieldsView`, `🎼️eigen-stages`, re-export) and 2D results window (`eigen_caption_terms`, caption); laws in `🎵️modal-buckling`, `⏱️eigen-budget`, `🎵️mode-wiring`, 2D `🔬️unit` and `🎼️eigen`; SciPy script and pinned vector under `🧫️fixtures/📐️euler-columns`.

Notes: (1) a `-p ...-results-window --lib` run of the 3D crate filters out the mode-wiring law because those tests are compiled into `semio-s-artifact-fem-3d-editor --test editor_app_2`; (2) with `C:\t\bk` as target the Windows command line of `rustc` for `semio-os-store-mutation-report` (356 `-L dependency=` flags) exceeded 32 767 characters (os error 206) once the dependency graph grew; the shorter target `C:\k` avoids it, so peers building with longer target paths may hit the same error on that crate; (3) cleanup: `C:\t\bk*` launchers, logs and scratch are deleted; the build target `C:\k` could not be removed by me (the safety check refuses removing a top-level directory), please delete it.
