# Numeric discrepancies Rust vs oracle vs expectation (2026-12-06)

Agent `numeric`. Oracle side verified in-process (`oracle_pass.py`, repo-managed `uv run --frozen --all-groups python`, `SEMIO_WORKSPACE_ROOT` set to the repo root). Rust side: see "Rust verification" at the end.

Result of the in-process oracle pass after the fixes: EN 1993 check-outcome 289/289, EN 1999 check-outcome 126/126 (were 285/289 and 121/126). EN 1997 check-outcome: expectation rows changed, re-run listed below.

## 1. EN 1993 `corr2-01..04` (EN 1993-1-8 4.5.3.2 / 4.5.3.3), joints `joint-w3`, `joint-w4` of `families-fail`

Data: fillet weld a = 5 mm, l = 200 mm, f_u = 510 MPa, S355 so beta_w = 0.9, gamma_M2 = 1.25. Joint `w3`: tension G 150 kN, Q 75 kN, shear 0. Joint `w4`: shear 60 + 30 kN, tension 150 + 75 kN. Weld-force leaves `weldForceLongitudinal` and `weldForceTransverse` are 0 in both.

Hand calculation:
- ULS (EN 1990 6.10, gamma_G 1.35, gamma_Q 1.5): tension 1.35*150 + 1.5*75 = 315 kN; w4 shear 1.35*60 + 1.5*30 = 126 kN.
- Simplified method 4.5.3.3: F_w,Rd = f_u a l / (sqrt3 beta_w gamma_M2) = 510e6*0.005*0.2 / (1.7320508*0.9*1.25) = 261.73 kN.
  - w3: F_w,Ed = 315 kN, utilisation 315/261.73 = 1.2035 (expected 1.2035206).
  - w4: F_w,Ed = hypot(126, 315) = 339.26 kN, utilisation 1.2962 (expected 1.29623135).
- Directional method 4.5.3.2 (equal-leg fillet, force along a leg, throat plane at 45 degrees): sigma_perp = tau_perp = F_t / (sqrt2 a l), tau_par = F_par / (a l); criteria sqrt(sigma^2 + 3(tau_perp^2 + tau_par^2)) <= f_u/(beta_w gamma_M2) = 453.3 MPa and sigma <= 0.9 f_u / gamma_M2 = 367.2 MPa.
  - w3: sigma = tau_perp = 315e3/(sqrt2*1e-3) = 222.7 MPa, equivalent = sqrt(222.7^2 + 3*222.7^2) = 445.5 MPa, utilisation 445.5/453.3 = 0.9827 (expected 0.98267045, status `unverifiedBasis`, below 1); criterion 2: 222.7/367.2 = 0.606.
  - w4: tau_par = 126 MPa, equivalent = sqrt(222.7^2 + 3(222.7^2 + 126^2)) = 496.0 MPa, 496.0/453.3 = 1.0943 (expected 1.09425551).

Finding: the expectations are right. Cause: a welded joint carries its ultimate shear along the weld axis and its ultimate tension as the transverse weld force (audit `🔍️audits/wave3/en1993-corr-2.md` of ticket NORM-COMPLETE-VISUAL-EUROCODE-PLUGINS, "Reading of the existing joint action leaves"). The later schema leaf `weldForceTransverse` was wired as the only transverse source in the Rust kernel and in both oracle rows, so a welded joint under pure tension reported utilisation 0.0 (and w4 only the shear part 0.481, the directional row of w3 was dropped). A joint pulled by 315 kN reporting 0.0 is wrong by the standard (4.5.3.1: every force transmitted by the weld is resolved).

Fix (root, symmetric to the existing `weldForceLongitudinal` fallback to the shear): the transverse weld force is `|weldForceTransverse|` when stated, otherwise the ultimate tension.
- Rust: `🧬️schema/💡️inferences/⚖️checks/🔗️special-checks/🔩️joint-checks/🦀️.rs` (`weld_perp`).
- Oracle: `🔮️oracles/🚦️check-outcome/🐍️.py` (simplified row) and `🔮️oracles/🚦️check-outcome/🧭️families/🐍️.py` (directional row), all under `🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any/`.
- New Rust test `welded_joint_tension_is_the_transverse_weld_force_in_both_weld_methods` (en1993 `🧪️tests/⚖️compliance/🦀️.rs`) pins the four hand values from the formulas above.
- Expectations in the feature are unchanged.

## 2. EN 1997 `bishop3d` slope-S1 / slope-S2 (EN 1997-1 11.5, GEO-3, SLOPE-05)

Data (`slope-extruded-pass`): h = 6 m, beta = 20 degrees, user circle centre (3, 11), R = 19.2 m, sand gamma = 19 kN/m3, gamma' = 10 kN/m3 (gamma_sat = 19.81), phi' = 32 degrees, c' = 5 kPa, water table 4 m below the crest, width 20 m, gamma_phi' = gamma_c' = 1.25 (De GEO-3, persistent).

Hand calculation (independent simplified Bishop, `scratchpad/numeric/bishop.py`, ground line, slices by midpoint, pore pressure 9.81 (gwl - y_b), converged to 3000 slices): tan phi_d = tan 32 / 1.25 = 0.49992, c_d = 4 kPa; F_2D = 3.41917 (60 slices: 3.41796), end gain 2 c_d Sum(b h rho) / (R Sum(W sin alpha) B) = 0.13722, F_3D = 3.55639, utilisation 1/F_3D = 0.281184 (60 slices 0.281285). Same procedure: `slope-extruded-fail` (phi' = 10, c' = 0, gain 0): F = 0.89304, utilisation 1.119772; `ground-showcase-pass` S2 (h = 8, beta = 26, circle (4, 12) R = 11, clay gamma 18.5 / gamma' 8.5, phi' = 24, c' = 5 kPa, width 1 m): F_2D = 1.54126, gain 1.54986, utilisation 0.323507.

Finding: the oracle (0.28116 / 1.11973 / 0.32349) is right; the expectations 0.30922 / 1.23194 / 0.33001 were stale (about 10 percent and 2 percent above the formula). The 60-slice Rust kernel code path (`slope_extruded`, `bishop_extruded`) implements the same formulas; its slice discretisation error against the converged value is below 3.6e-4.

Fix: feature expectations replaced by the hand values; the oracle is unchanged; the new Rust test `extruded_slope_body_matches_the_converged_bishop_hand_values` (en1997 `🧪️tests/⚖️compliance/🌐️entity-check-laws/🦀️.rs`) pins the converged hand values at relative 1e-3. Tolerances of the feature (5e-3, 1e-2) are unchanged.

## 3. EN 1999 fatigue and fire rows

### 3a. Fatigue rows (5 rows incl. `pass-01`, `pass-30`, `fail-31`, `fail-32`)

Data: detail category 71 (Delta sigma_C = 71 MPa at N_C = 2e6), m1 = 4.3, m2 = 6.3, N_D = 5e6, N_L = 1e8, N = 6e6; document annex `De`.
- Delta sigma_D = 71 (2e6/5e6)^(1/4.3) = 57.374 MPa; Delta sigma_L = 57.374 (5e6/1e8)^(1/6.3) = 35.662 MPa; Delta sigma_R(6e6) = 57.374 (5e6/6e6)^(1/6.3) = 55.737 MPa.
- With gamma_Mf = 1.0 (the old expectations): range check 35/55.737 = 0.627946, D(35 MPa) = 0 (35 < Delta sigma_L), D(90 MPa) = 6e6 / (2e6 (71/90)^4.3) = 8.3167, range 90/55.737 = 1.61472. These are exactly the expected 0.627946054 / 0 / 8.3167404 / 1.61471842.
- With gamma_Mf = 1.35 (registry `ndp.en1999.gamma-mf`, `naDe` 1.35, EN recommended 1.0, status unverified): range check 35 / (55.737/1.35) = 0.847727, D(35 MPa) = 6e6 / (5e6 (57.374/47.25)^6.3) = 0.353194 (47.25 > Delta sigma_L), D(90 MPa) = 30.2265, range 90 / 41.287 = 2.179870. These are the oracle and the Rust kernel values (`AnnexParams::for_choice(annex)`).

Finding: the formulas of all three sides agree; the expectations were written for gamma_Mf = 1.0 (annex EN) while every fixture document declares annex `De`, for which the registry says 1.35. Fix: expectations of the five rows recomputed (hand script `scratchpad/numeric/fat.py`): 0.847727172, 0.353194112, 30.2265340, 2.17986987; `pass-30` stays status pass. Tolerance stays 1e-6.
Open for a human (not decidable offline): 1.35 for the De column is registered `unverified` ("gamma_mf EN 1.0 / DE 1.35, as used by the artifact"); the printed EN 1999-1-3 Table 2.1 gives 1.0 to 1.3 depending on damage tolerance and consequence class and I could not confirm 1.35 in DIN EN 1999-1-3/NA. If the double-key changes it, only these five expectations and the new test (which reads gamma_Mf from the registry) follow automatically except the five feature numbers.

### 3b. Fire `fail-07` (`en1999.1-2.fire.fire-1`, 2e6 vs 1e6)

At theta_a = 180 degrees start and 600 s the member temperature is above 550 degrees, so k_theta = 0 and every resistance in the sum N_t, N_c, M_y, M_z vanishes. A vanishing resistance is an infinite utilisation; the repository reports every such term as the single ceiling 1e6 (rows `fire.buckling`, `fire.ltb`, `6.2.7.vt`, `6.2.8.mv` all expect 1e6). The Rust sum of two ceiling terms gave 2e6, the oracle capped the sum (1e6). Fix: the Rust kernel caps the sum as well (`FIRE_UTILISATION_CEILING` in `🧬️schema/💡️inferences/⚖️checks/🔥️fire-fatigue-checks/🦀️.rs`, in `fire_utilisation_at` and in `check_fire`), expectation `fail-07` set to 1000000. Covered by the new Rust test `fatigue_and_fire_rows_follow_the_hand_s_n_curve_and_the_fire_ceiling` (en1999 `✅️compliance-gates`).

## Rust verification

Not yet confirmed at the time of writing: the shared cargo capacity queue held the first job for over 25 minutes (`cargo-orchestration: not enough free memory`). Three single-test jobs run strictly one after the other, started with `SEMIO_AGENT=numeric`, `SEMIO_AGENT_SESSION` unset, `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p <crate> -- <filter>`:
1. `semio-s-artifact-norm-en1993-schema`, filter `welded_joint_tension_is_the_transverse` -> `🗑️generated/numeric-1993.log`
2. `semio-s-artifact-norm-en1997-schema`, filter `extruded_slope_body_matches` -> `🗑️generated/numeric-1997.log`
3. `semio-s-artifact-norm-en1999-schema`, filter `fatigue_and_fire_rows_follow` -> `🗑️generated/numeric-1999.log`
Queue script: `run-numeric-rust-queue.sh` (jobs 2 and 3 start when job 1 has written its `exit` line). A log ending in `exit 0` after `test result: ok` confirms the Rust side; delete the three logs (and the `🗑️generated` folder) afterwards. Until then the Rust-side claims are by code reading: the 1993 kernel change is the one line `weld_perp`, the 1999 change is the ceiling cap, the 1997 kernel is unchanged.
Not verified by Rust: the new test file additions compile only by inspection (paths of the `include_str!` fixtures, `decode_*_snapshot_json`, `na_de::AnnexParams::de()`).
