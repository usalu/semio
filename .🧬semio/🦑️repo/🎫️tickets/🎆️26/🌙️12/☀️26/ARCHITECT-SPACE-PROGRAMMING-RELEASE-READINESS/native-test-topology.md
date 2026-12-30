# Architect native test topology

Source-derived test paths below follow `repo test-rust --help`: underscore crate identifier followed by the actual nested Rust module and test name. This is a source audit, not a compiled `--list`; no test has been executed by this audit. `test-file --dry-run` itself waited on capacity and that audit-owned request was cancelled before execution. Use `repo test-rust -- <selectors...>`; it groups same workspace/target and checks that requested tests actually ran. `repo test-file` is file/suite-routed, not a substitute for proving an arbitrary Rust test module is mounted.

## Catalog crate

`semio-s-artifact-architect-program-catalog` (`🧬️schema/🗄️registers/🗂️catalog/📦️packages/🦀️rust/Cargo.toml`) mounts `🔺️diff/🧪️tests/🔬️unit/🦀️.rs` under `standards::v1::subsets::any::schema::diff::tests` and `💡️inferences/🧪️tests/🔬️tests-validate/🦀️.rs` under `...::schema::inferences::tests_validate`, both cfg(test), at the catalog package root `🦀️.rs:33-44,82-88`. Exact selectors:

```text
semio_s_artifact_architect_program_catalog::standards::v1::subsets::any::schema::diff::tests::cold_projection_retains_unmodified_allocations_and_rejects_atomically
semio_s_artifact_architect_program_catalog::standards::v1::subsets::any::schema::inferences::tests_validate::requirement_cursor_matches_fixture_and_validator_in_both_locales
semio_s_artifact_architect_program_catalog::standards::v1::subsets::any::schema::inferences::tests_validate::element_reference_cursor_matches_validator_and_fixture
semio_s_artifact_architect_program_catalog::standards::v1::subsets::any::schema::inferences::tests_validate::following_cursor_uses_element_membership_and_matches_validator
semio_s_artifact_architect_program_catalog::standards::v1::subsets::any::schema::inferences::tests_validate::terminal_conflict_cursor_matches_validator_and_fixture
```

## Panels crate

`semio-s-artifact-architect-program-panels` mounts its private `mirror` at package root `✏️editor/📌️panels/📚️catalogue/📦️packages/🦀️rust/🦀️.rs:7-9`; mirror mounts `🚪️io/🦀️.rs` as `io::component` at `🪞️mirror/🦀️.rs:31-35`, which cfg(test) mounts `🚪️io/🧪️tests/🔬️unit/🦀️.rs` at `🚪️io/🦀️.rs:75-77`. Exact selector:

```text
semio_s_artifact_architect_program_panels::mirror::standards::v1::subsets::any::io::component::tests::adjacency_import_moves_by_identity_and_keeps_rejected_rows_intact
```

## Inferences crate

`semio-s-artifact-architect-program-inferences` mounts `💡️inferences/🦀️.rs` as `schema::inferences::component` (`📦️packages/🦀️rust/🦀️.rs:23-27`), whose `check_results` module mounts `🧪️tests/🔬️tests-check-results/🦀️.rs` cfg(test) (`💡️inferences/🦀️.rs:95-97`, `📚️check-results/🦀️.rs:209-211`). Both `manifest.json` and `frontier.json` exist beside it. Exact selectors:

```text
semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::schema::inferences::component::check_results::tests::native_manifest_admission_matches_neutral_contract
semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::schema::inferences::component::check_results::tests::staged_admission_matches_every_neutral_case_at_one_step_frontiers
semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::schema::inferences::component::check_results::tests::staged_admission_cancels_and_retires_at_every_frontier
semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::schema::inferences::component::check_results::tests::staged_limits_match_neutral_policy_vectors
```

The requested test modules are mounted in these library test targets; no orphan among them was found. Compiling a package as somebody else’s dependency does not enable its cfg(test), so invoking the root artifact package alone is not a substitute for these three package test targets.


Follower receipt `20261227T023243421Z-31018-1etjmc` now waits for the existing native batch's exact terminal success, then launches 15 selected library tests across the catalog, panels, and inferences packages. Its process was observed live waiting, with no follow-up compilation started. The selectors also include the mounted adjacency paging/EN-DE render tests. The later genesis-specific regression is mounted with the other validation tests and still requires its own selection.
