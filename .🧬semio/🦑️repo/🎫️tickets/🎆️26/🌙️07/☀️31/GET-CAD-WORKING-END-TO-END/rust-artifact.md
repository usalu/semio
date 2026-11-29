# Rust artifact (cad workspace + bridge): interim report

Status: CHECK GREEN, TESTS NOT YET RUN TO COMPLETION. `cargo check --workspace --all-targets --keep-going` passes for the whole cad workspace (rust-check12 plus a rerun of the sqlite target, rust-check13: EXIT 0). `cargo test --workspace --no-fail-fast` has not produced results: run 1 was SIGTERMed by another session, run 2 hit an in-flight framework edit (`CancelTokenAlias`), run 3 hit an in-flight framework edit in `semio-plugin-guest-contract` (not cad), run 4 (`rust-test4.log`) was started and queued behind other agents on the shared target lock; the host was thrashing at the time of writing. Not-run is not passed: 0 test results exist yet. Bridge (`$P/🏭️bridge`) not compiled yet.

## Environment
- `repo cargo` was cancelled externally mid-run (SIGKILL from another repository:command) and is slow to start; fell back to native cargo.
- Native script: `$T/rust-native.sh` (unsets wrapper, `CARGO_BUILD_RUSTC=rustc`, target `/Users/ueli/t/cad-test`, `-j 4`). Needed because `.cargo/config.toml` sets `build.rustc` to a TS ingress script.
- Error digest helper: `$T/errs.sh <log>`.

## Runs
- `cargo check --workspace --all-targets --keep-going`: all library crates compile; remaining errors are test targets only (114 error lines in rust-check7).

## Fixed so far (root causes)
- Mutation tests (create/delete-*-model, delete-drawing, change-reference-*, move-reference, replace-reference*): stale; diff schema is now positional (`CadModelSlot{child}`, `CadReferencesDelta{removed,inserted,moved,modified}`, `CadDrawingsDelta`). Asserts rewritten against the committed (already updated) diff fixtures. Script: `$T/fix-mutation-tests.py`.
- editor `import-file`: non-ASCII in a byte-string literal -> `r#"..."#.as_bytes()`.
- inferences `scene-compute`: dead `#[cfg(test)] use crate::CadWorkingScene` removed; `align_mesh_to_host_snapshot_centroid` made `pub` (used by the editor unit tests).
- editor unit tests (`cad_editor_unit`) could never see editor-private items after the editor split. Now mounted in-crate (`mod unit` under `#[cfg(test)]` plus `extern crate self`), target removed from the `cad` package, dev-deps added to the editor Cargo.toml. Visibility widened to `pub(super)` for `prepare_*/admit_*` preparation fns and `CadMediaWork` test hooks; `object_tree_item` is `pub`.
- window_config test: format-string braces escaped, `restore_fixture_window_config` + `WindowConfigPack.source.pair()`, `Arc<ViewModel>`.
- demo example test: `semio_os_store_test_support::assert_subset_roundtrip`.
- pane smoke target: missing `document` import.
- Framework API drift ported in editor unit tests: `prepare_child_one(effect)` via `run_fixture_effect`, `close_child_original`, `AppOperationContext.retained`, `command_from_action(&mut,&mut).await`, `settle_framework_reserved_admission(..., cx)`, `decode_envelopes/encode_envelopes`, archive load via `admit_document_archive_load`+`settle_document_archive_load`, member-authority via `close_owned_step_cold` / `close_uninstalled_owners_step_cold`.

## Update
- editor unit tests fully ported (compile), sqlite snapshot test ported (`original_owners::{decode,encode}_native/export_sqlite/import_sqlite`, `IoOutcome.value`, removed `Observation.requests`), cad-model dev-deps added (`semio-plugin-reactor-app`, `semio-framework`, `semio-framework-job`), `CANCEL_TYPED_OPERATION_ACTION_ID` replaced by the literal wire id `cancelTypedOperation` in the import-and-progress test (constant is private in the framework), transform `RemoveElement` import added (interactions agent's half-finished edit), media-pricing test builds `Media` directly (the old construction-heap accounting API is gone).
- Python oracle `interaction/languages`: 60 specs, 615 texts, 0 defects. `mutate-cad-1` python oracle runs under the Rust harness, not yet executed.

## Open
- editor lib test (unit modules still to port: media pricing, view-model, rendered-scene, contributions, command-fixtures remaining sites), `cad_io_sqlite_snapshot` (29, retained-work API), import-and-progress `CANCEL_TYPED_OPERATION_ACTION_ID` private (io-progress agent), bridge not yet checked, python/ts oracles not yet run except interaction languages oracle (60 specs, 0 defects).
