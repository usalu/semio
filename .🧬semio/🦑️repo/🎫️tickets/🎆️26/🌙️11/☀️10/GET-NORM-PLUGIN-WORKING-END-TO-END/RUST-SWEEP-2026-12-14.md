# 🦀️ Rust sweep of the norm artifacts, 2026-12-14 (partial, paused)

Method: graph-free `repo cargo --store=shared --configuration=prototype [--parallelism=1] -- test --manifest-path <artifact>/Cargo.toml --workspace`, serial. Raw output was kept under `🗑️generated/rust-sweep/<project>.txt`.

Paused by the coordinator (Rust image 1.8 GiB free). `run2.sh`, `run3.sh` and my en1992 cargo were stopped. No cargo is running from this session. Resume only on "RESUME".

| Project | Verdict | Counts | Notes |
|---|---|---|---|
| en1990 | FAIL | 76 passed, 15 failed | ownership moved to another agent; see below |
| en1991 | FAIL | 62 passed, 5 failed | ownership moved to a dedicated fixer; see below |
| en1992 | not run | | blocked on the cargo lane pool, then paused |
| en1993 to en1999, din4108, din16798, din18599, iso16757, vdi3805 | not run | | |
| mechanics (`🧮️mechanics/📦️packages/🦀️rust`) | not run | | |
| artifact-contract (cargo package `semio-s-artifact-norm-contract`, norm workspace `-p`) | not run | | `run3.sh` was to run it last |

## Root causes fixed
1. en1990 `fixture_path!` base bug. `fixture_path!` resolves relative to the manifest dir of the compiling crate, but five sites in the compliance-report test still used file-relative `../../../../` paths, so the oracle script and catalogue fixture were not found. They now use `../../🏅️standards/🔖️1/🪆️subsets/✳️any/…`.
   - File: `🗿️artifacts/⚖️en1990/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🔬️compliance-report/🦀️.rs`.
   - A static scan of every `fixture_path!` site in all artifact crates (resolved against the crate that compiles the test) found no other broken site.
2. en1991 oracle fixture units. `m2` and `W/m2` violated the harness schema pattern `^(1|[A-Za-z]+(?:[*/^][A-Za-z0-9]+)*)$`. They are now `m^2` and `W/m^2`.
   - Files: `🗿️artifacts/🏋️en1991/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🔮️oracle-cases/third-party-v12-rows.json` (2 sites) and `third-party-w3-rows.json` (6 sites).
   - Not rebuilt; en1991 is now owned by another fixer.

## en1990 failures observed (before the fix; now owned by another agent)
- 4 tests hit the missing oracle or fixture path (cause 1): `catalogue_matches_the_independent_python_oracle`, `table_d1_matches_the_student_t_derivation_of_scipy`, `table_d2_stays_within_the_scipy_closed_form_band`, `snapshot_checks_match_the_brute_force_python_oracle`.
- `an_allowed_psi_override_changes_the_combination_and_warns_with_the_annex_value`: left `UnverifiedBasis`, right `Warning` (compliance-report line 1176).
- `exclusive_variable_group_never_acts_together`: exclusive pattern loads 241750 must stay below independent loads 223750 (line 810).
- `every_emitted_check_family_is_traced_or_an_infrastructure_family`: `en1990.e90.04.durability-period.case-durability` has no spec-trace row (line 1361).
- `every_traced_verification_id_is_realised_by_a_document_check`: spec-trace fragments no document emits: `en1990.table-2.1.category`, E90.10, E90.11, E90.12, E90.17, E90.18 (line 1144).
- `invalid_unjustified_unknown_and_superseded_override_rows_never_reach_the_generator`: left None, right Some(0.2) (line 1237).
- `table_2_1_bridge_category_remedy_flips_to_pass`: "category fail for bridge" (line 266).
- `the_kernel_deck_modes_and_the_modal_superposition_show_resonance_and_damping`: modes.frequencies[1] and [2] outside 2 % and 3 % of 16.0 and 36.0 (line 1306).
- `the_modal_superposition_matches_the_scipy_oracle`: v 54 zeta 0.01, computed 4.254 against oracle 3.889 (line 1342).
- `every_editable_leaf_changes_a_check_when_perturbed_in_applicable_scope`: many `building:members[id=beam-B1]` leaves have no check influence (line 511).
- sqlite snapshot, 2 tests:
  - `…all_neutral_fields_and_empty_owned_domains`: fixture JSON stores integer `0` where serialisation gives `0.0`.
  - `…annex_tables_carry_rows_with_exact_references_and_columns`: reliability-analysis row `values[7]` is "normal", the test expects "gumbel 世界" (column index drift in `🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs`).

## en1991 failures observed (owned by a dedicated fixer)
1. `third_party_libraries_reproduce_the_blessed_oracle_cases`: unit pattern (fixed, cause 2).
2. `regen_dsl_and_pack_assets_match_the_codecs_or_bless`: `🖼️assets/🌉️bridge-showcase/🌉️bridge-showcase/🗣️.dsl.semio` is stale (6471 bytes, expected 6475). Needs `SEMIO_UPDATE_GOLDEN=1` and the regen tests.
3. `wave_3_collections_are_checked_against_hand_computed_values_with_remedies_and_unverified_basis`: writing the remedy of `en1991.2.group.selected` does not clear the Fail (line 951).
4. `scope_aware_perturbation_of_editable_leaves`: perturbing `mixedTerrainDistance` on `office` changes no check (line 779).
5. `every_spec_id_is_traced_to_a_check_the_documents_or_design_cases_emit`: no emitting check for E13.06 (`en1991.1-3.roof-parapet-drift.`), E14.07, E14.12, E14.14, E14.15, E15.02 and E15.05.

## Infra notes
- `repo run <project>:test` queues behind the graph-plan and the Play release build, so I used graph-free `repo cargo`.
- After the capacity wait limit (300 s), cargo ingress also refused with "lane pool cannot hold a new lane" (16.2 GB needed against a 15973 MiB image, 0 MiB of idle lanes). `repo cache gc` cannot help while lanes are held. The retry loop in `run2.sh` handles this and the capacity-wait failures (up to 40 attempts, 120 s apart).
- Processes I started were stopped on pause; processes of other agents were not touched.

## Files changed
- `🗿️artifacts/⚖️en1990/…/🔬️compliance-report/🦀️.rs` (five `fixture_path!` arguments).
- `🗿️artifacts/🏋️en1991/…/🔮️oracle-cases/third-party-v12-rows.json` and `third-party-w3-rows.json` (unit spelling).
- Own scripts and outputs in `🗑️generated/rust-sweep/`, to delete when the sweep finishes.
