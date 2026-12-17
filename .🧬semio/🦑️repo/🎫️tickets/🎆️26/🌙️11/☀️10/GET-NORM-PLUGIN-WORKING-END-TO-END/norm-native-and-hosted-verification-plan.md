# Norm native and hosted verification plan — 2026-12-13

These are planned commands, not passed results. Run only after the current Play lane releases capacity and through normal repository admission. Each EN/DIN/ISO artifact has its own Cargo workspace; the top-level `Cargo.toml` has none of these artifact members. Explicit manifest paths prevent accidentally asking the top-level workspace for missing packages. Use separate calls because Cargo accepts only one test filter per invocation. Run unfiltered suites for the strongest owner coverage and inspect nonzero test counts and failure reports.

## EN 1998 native

```sh
repo cargo --configuration=prototype --parallelism=1 --store=shared -- test --manifest-path '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🫨️en1998/Cargo.toml' -p semio-s-artifact-norm-en1998 -p semio-s-artifact-norm-en1998-editor -p semio-s-artifact-norm-en1998-schema-formulas-worked-examples --lib
```

The worked-examples library mounts the actual catalogue test module, including `frp_chord_rotation_uses_the_corrected_confinement_and_requires_wrap_extent` (C98-65), `frp_end_lap_verifies_yield_plus_reduced_plastic_rotation` (C98-66), and C98-43–64 cases. The root artifact owns tank mutation/aggregate/SQLite tests and the C98-56 linked-assessment replay. The editor library owns its catalogue panel tests. An exact filter may be appended after `--lib` for diagnosis, but use one filter at a time; it does not replace the full run.

## DIN EN 16798 native

```sh
repo cargo --configuration=prototype --parallelism=1 --store=shared -- test --manifest-path '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/Cargo.toml' -p semio-s-artifact-norm-din16798 -p semio-s-artifact-norm-din16798-checks --lib
```

The artifact root mounts `checks_compliance::refrigeration_parameter_evidence_respects_method_scope` and `checks_compliance::cooling_sizing_report_matches_neutral_vectors`; the checks library mounts the Part 17 report unit `refrigeration_parameters_match_neutral_vectors`. VE-51/52 archive and model correctness should also be checked by the root SQLite tests, not only the checks library.

## ISO 16757 native

```sh
repo cargo --configuration=prototype --parallelism=1 --store=shared -- test --manifest-path '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.toml' -p semio-s-artifact-norm-iso16757 -p semio-s-artifact-norm-iso16757-mutations -p semio-s-artifact-norm-iso16757-diff --lib
repo cargo --configuration=prototype --parallelism=1 --store=shared -- test --manifest-path '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/Cargo.toml' -p semio-s-artifact-norm-iso16757-editor --test integration decimal_selection_condition_is_visible_and_undoable_in_both_languages
```

The mutation library owns `selection_class_and_constraints_round_trip`; the diff library owns keyed selection-row laws; the artifact root owns SQLite snapshot laws. The bilingual editor witness is an explicitly declared integration target and is **not** included by `--lib`. The separate identity-bearing removal workflow was still under implementation at this audit; do not infer its completion from the existing add/roundtrip witness.

## Hosted release routes

The active watcher is tied to producer `20261213T112409394Z-64714-ygy9in` and will run its selected-cohort release verify, DIN16798 route and all-routes commands only after producer success. For subsequent explicit route diagnosis against a verified, held release cohort, examples are:

```sh
NORM_ROUTE_IDS=en1998 repo --tool=semio --workers=off run @semio-tech/semio-tech-play:test-release-norm-routes --configuration=release --parallel=1
NORM_ROUTE_IDS=din16798 repo --tool=semio --workers=off run @semio-tech/semio-tech-play:test-release-norm-routes --configuration=release --parallel=1
NORM_ROUTE_IDS=iso16757 repo --tool=semio --workers=off run @semio-tech/semio-tech-play:test-release-norm-routes --configuration=release --parallel=1
```

Each route suite carries its table's English and German cases. The EN 1998 overview currently names AS-21/C98-65 and AS-22/C98-66; the DIN hourly suite selects VE-52. A successful watcher can prove only the cohort and source cut it actually checks; its selected manifest digest does not establish producer identity. The current producer captured at 11:24 UTC; EN1998 catalogue and overview files were modified again at 11:34–11:35 and cannot be claimed as part of that snapshot without exact ledger evidence. The source gate may legitimately reject the resulting older component cohort against live source; a later fully captured release is needed for newer cases. The bundled route and owner-scoped dependency installation remain unverified. No build, test, or product mutation was performed for this plan.
