# EN 1998 workspace to green (2026-11-30)

Status: in progress; see the final section for the last full-workspace run. Work in the shared worktree, no git state changed.

## Root causes found

| # | Cause | Where fixed |
|---|---|---|
| 1 | The enum retyping left 16 `🚦️check-outcome/seismic-*` fixtures without the bridge fields `importanceClass`, `verticalPeriodS`, `pierCrackedInertiaRatio`; every consumer failed with `missing field importanceClass` (20+ `schema_compliance` tests, tie-beam tests, spec trace). | fixtures, defaults of the compliant example (2.0, 0.0, 1.0) |
| 2 | `CheckReport::complies()` is false with an unverified basis (`UnverifiedBasis`); all EN 1998 NDPs are unverified, so the compliant-example tests asserting `complies()` or `Pass` could never hold. The other families already assert `failing()` is empty and `complies() == unverified().is_none()`. | test assertions in `schema_compliance`, `structures_tests`, `inferences` |
| 3 | `en1998.1.<b>.regularity.claim` only gave a remedy when exactly one of the two flags was false. | production: a remedy per false flag |
| 4 | Binary mutation protocol `📡️.protocol.semio` named seven case records in camelCase and two as `r-k-n` / `x-m`, so `kind_of` found no record (`insert-case`, `remove-case`, `change-case-*`, `change-assessment-rkn`, `change-storey-drift-xm`). | protocol file |
| 5 | Diff patches with `nest` emitted scalars first, collections last; the committed order is the schema order (TypeScript twin). `row_patch!` supports a trailing `set` block for exactly this. | four patches in `🔺️diff/🧱️rows/*` |
| 6 | Third-party oracle files: `annex` written `De`/`En` while the harness schema allows `de`/`en`; `third-party-w3-3.json` lacked `beta`. | oracle case fixtures |
| 7 | Compliance oracle ignored the 20 % `q` reduction of buildings irregular in elevation; soil-profile oracle left Youd's r_d on below 9.15 m while the Annex B stress ratio has none. | oracle scripts |
| 8 | Pier oracle interpolated the moment linearly over curvature steps of 36 % of the yield curvature (5.7 % low at N = 0); now a second curve over the bracket with a sixth of the step. | `🔮️oracles/🌉️pier-stiffness` |
| 9 | A section without tension reinforcement returned a stiffness (concrete-only fibre section); the documented behaviour is no stiffness. | `RcMember::fibre_response` |
| 10 | Spec-trace tests did not seed the design-case catalogue, so `C98-xx` entries had no check. | tests |
| 11 | The showcase lacked what its tests describe (slope `sl-2` on layer `l7`, pile of `fd-3`, liquefied `l7`, a_gR different from the derived value). | showcase fixture |
| 12 | `accidentalEccentricityRatio` was computed but only printed; it now enters δ. | checks and scene response |
| 13 | Silo `si-1` axial resistance (2 MN) was below its own weight under the correct ψ_E of category E. | compliant example |
| 14 | Stale expectations: marker ids `reference:*`, DE ground labels without rock/transition wording, hoop spacing of the heavily loaded column, enum swap helper of the perturbation test. | tests and field meta |

## Verification state

Only the first fix batch was verified by a run (`🗑️generated/en1998-fix/c1.out`, `-p` runs of six targets): examples (11), scene-analysis (6), worked-examples (69) and the mutation payload law passed; `schema_compliance` went from 30 to 18 failures, `inferences` 1, `mutation_vectors` 1. Everything after c1 is unverified because no run could be completed:

- the capacity queue held each run for 20 to 60 minutes;
- runs d1 to d7 died before compiling on infrastructure errors of other sessions (crate `semio-plugin-instance-jobs` over its source boundary, `.storybook` edited continuously so no stable snapshot, `snapshotAliveV1` export missing, `Bounded physical current reset intent required`, a symlinked lease database); the last run was cancelled in the scheduler queue.

No final full-workspace run exists. Nothing is claimed green.

## Changes after c1, unverified

- tests: `with_case_catalogue` in both spec-trace tests, `holds()` for `Pass | UnverifiedBasis`, `failing()` empty plus `complies() == unverified().is_none()` (the pattern of the other families), enum swap helper (`De`/`En`, `i..iv`, `declared`/`simplified`, categories), perturbation test collects all four bases before asserting, `by_spt` uses combination C-R;
- production: `x = 0.5 L_e + e0 + e_ai` in the torsion check and in the scene response, `a_s1 > 0` required for a fibre response, remedy per false regularity flag, silo `si-1` `n_rd_n` 5 MN in the compliant example, protocol record names, four `row_patch!` declarations in schema order;
- fixtures: 33 mutation diffs regenerated from the produced diffs of c1 (stale content: duplicated `Renamed` building patches in the case leaves, tie-beam foundation ids) and brought to schema order with the TypeScript twin as template (the other 109 are byte-identical to HEAD again); showcase fixture gained `sl-2` on `l7`, a pile for `fd-3`, `l7` n160 4, a_gR 0.8 against the derived 0.6; 16 check-outcome fixtures gained the bridge fields; oracle cases lower-cased `annex` and `beta` for w3-3;
- the shared vector helper `✏️s/🧪️tests/🧪️mutation-vectors/🦀️.rs` now also records the produced diff on a pure key-order breach.

## Known open items

1. `every_editable_leaf_perturbation_changes_report` is now scope-aware (coordinator decision, pattern of EN 1992): a leaf template (indices wildcarded) must change the report in at least one of 16 bases; each leaf tries two perturbations (x1.1 and x0.9, 0.1 and 1.0 for zero) so clamps such as kW <= 1 do not hide it. Bases: the eight example documents, `compliant_de_structures`, `full_showcase`, and six dedicated scope bases (`walls` with positioned walls and declared stiffness, `details` with non-structural element, capacity-design sums, timber connection and masonry wall, `joint` with a neighbouring building, EN with alluvium, soft clay and SPT inputs). No exemption list. Unverified: it has not been compiled or run.
2. Scene goldens: run `q3` is queued with `SEMIO_UPDATE_GOLDEN=1` and `SEMIO_MUTATION_VECTORS_PRODUCED_DIR`; it regenerates them in the same pass. Not yet run (scheduler queue position 8 for over 25 minutes).
3. The pier oracle now takes about 4 to 7 minutes (two passes); the value at N = 0 was 0.5 % below the Rust kernel in the one run made with it.
4. `numpy` is available in the workspace Python environment (2.5.0); the system `python3` has none, which is irrelevant for the tests.
