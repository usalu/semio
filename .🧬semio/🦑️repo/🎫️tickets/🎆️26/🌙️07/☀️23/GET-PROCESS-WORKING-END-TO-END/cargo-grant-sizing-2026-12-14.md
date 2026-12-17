# Cargo grant sizing from the named crate graph (2026-12-14)

Symptom: `repo cargo ... test -p <process3d crates>` waited 900 s for 721 MB of grant growth of `semio_s_artifact_process_process3d_document_records` (needs 2769 MB, grant 2048 MB) and ended with `parent-memory` / `NOT RUN (capacity)`.

Root causes found:
1. The peak-hint store (`cargo-peak-hints/<package>.json`, written by the compiler broker when it grows or refuses a unit) was read only for the first `-p` package of the lineage (`lineage_package`), never for the other named packages nor for their dependencies, so a multi-package invocation started at the flat typical-unit grant.
2. The broker took its hint directory only from an explicit `SEMIO_HOST_CAPACITY_DIRECTORY` in the child environment, while the warden directory used the resolved gate default. A launch without the override therefore never left a hint (no record exists for the document-records package in `~/Library/Caches/semio/host-capacity/cargo-peak-hints`).

Fix (initial grant sized from known unit estimates, so a unit that fits the machine no longer depends on growth):
- `cargo-grant/🦀️.rs`: `named_packages(args)`, `dependency_closure(lock, roots)`, `closure_peak_hint(dir, lock, packages)` (largest record over the dependency closure of all named packages, largest record of the directory for a workspace or bare class), `nearest_lock`. `learning.rs::cargo_request` prices `per_job` at `max(unit, closure hint)`.
- Session (`repo cargo` native): `hint_directory` is the resolved capacity directory, the same one the warden uses.
- Portable TS twin: `cargoNamedPackagesV1`, `cargoDependencyClosureV1`, `cargoClosurePeakHintV1`, `cargoNearestLockV1`; wired into `tools/run` and `host-capacity` sizing instead of the single-package lineage hint.
- Fixture `tests/cargo-grant/fixtures/peak-hint-lineage.json` (multi-package and versioned-spec cases added), independent Python oracle `oracle/peak-hint.py --check`, Rust test `the_initial_grant_covers_the_largest_unit_of_the_named_graph`, Bun test in `tests/cargo-grant/🟦️.ts`.

Residual: the very first build that meets an unknown 2.8 GB unit still starts at the typical grant and relies on growth; its refusal now leaves the hint, so the next run is sized right. Growth priority over queued work in the ledger is unchanged.

## Verification
- `repo test-file` on `tests/cargo-grant/🟦️.ts` (incl. the Python oracle `--check`): 24 pass, 0 fail.
- `repo cargo ... -- test -p semio-framework-capacity-run-request --lib cargo::tests`: 3 pass, including `the_initial_grant_covers_the_largest_unit_of_the_named_graph`. (`repo test-rust` currently fails with `command.cargo-native-only` because it routes Cargo through the TS door; unrelated to this change.)
- `repo run repo-mcp:install` ok (generation b1d7e600...).
- Seeded `~/Library/Caches/semio/host-capacity/cargo-peak-hints/semio-s-artifact-process-process3d-document-records.json` with 2769 MB (the broker's own estimate from the log), so the next run starts at that grant instead of re-learning through a 900 s refusal.
