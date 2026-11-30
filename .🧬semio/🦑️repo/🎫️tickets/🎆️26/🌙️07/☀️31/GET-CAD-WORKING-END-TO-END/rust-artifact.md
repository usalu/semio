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

## Interim test counts (run t12, lane A, `cargo test --workspace --no-fail-fast`)
96 targets, 466 passed, 94 failed in 17 failing targets. cargo check --workspace --all-targets is clean.

Clusters and status:
- A. panels (artifact/catalogue/inspection) "UI arena has no accepting lifetime registration": fixed by `FixtureUiArena::admit()` at the top of every panel test (unverified until rerun).
- B. history-edit acceptance faults (cad_pane_smoke, panels, transform_tool, window_config, editor fixture publication): handled by the history agent.
- C. Editor unit tests moved in-crate use `fixture_path!` relative to the editor manifest: 55 paths re-based (+5 `../`); `bun` missing on PATH for sqlite oracle tests: launcher now exports the repo-provisioned bun dir.
- D. mutations: delete-*-model tests flipped to plain `apply(decoded diff) == after` (the slot wrapper fixes the old null hole); five reference diff fixtures now carry the explicit-null patch fields the canonical encoder writes; `deleting_a_middle_row_inverts...` builds a drawing-dialect target.
- E. cad-config `print_op` printed no keyword: added `#[dsl(keyword="set"|"contributions")]` on `SetEdit`/`SetContributionsEdit` (product bug).
- F. inferences `construct_query_entry_point...`: nodes expose `id`/`kind` only, query now returns `s.id, h.id`.
- G. interaction `edit.split` rejected by kernel imprint (graph cycle): reported to the interactions agent with exact text.
- Not yet run: bridge, doctests of cad-commands (1 doctest failure seen, not yet analysed), kernel sweep/queries runs, named runs for other agents.

## State at 15:50 (lane A idle for me by coordinator order; fixers have priority)
- t12 (workspace): 466 passed / 94 failed (17 targets). t13 (mutations, config, inferences, model, editor lib+tests after fixes): 321 passed / 25 failed (19 targets); remaining t13 failures: ~15 history/reload cluster (history agent), UI-arena in two editor tests (fixed after t13), four geometry-import retention tests (see below), media-reference diff (fixed after t13), DWG oversize (decision pending, see below), import notices, example-load archive terminal page.
- Doctest cad-commands: ok (d1.log, EXIT 0). Chooser/import-admission/open-file/load-raw: 4 passed (n2.log). Interaction commits test: still FAILS on `edit.split` (kernel imprint cycle on the L-shaped top face of the union operand, unmerged slit edge in the union result; documented by the interactions agent, kernel issue). Bridge, sweep, queries, load_budget/history/forest narrow runs: NOT RUN (chain stopped by the coordinator).
- Product fixes made on the Rust side: cad-config `print_op` keyword (`#[dsl(keyword)]` on SetEdit/SetContributionsEdit); construct-query graph `node_property` now answers `id`/`name`/`kind` (product was wrong, the test was right: `RETURN s.name` returned null although `node_name` returns the id and the framework reference graph answers `name`); `replace-reference-media` diff is now sparse (only changed fields; test and fixture were right, the product emitted an unchanged orientation clear).
- Fixtures: five reference-diff fixtures got explicit-null patch fields because the canonical encoder writes every patch field; the independent Python reference (mutate-cad-1) does not model the diff encoding, so it neither confirms nor refutes this; the diff TS tests read the same fixtures and must be re-run by the TypeScript agent.
- DWG: exported unit-box DWG is 129109 base64 chars vs import ceiling 49152 (fixture `maximumBytes`, retained-jobs `rawWireBytes`, TS test); decision with coordinator (option: ceiling derived from the shell staging maximum 4 MiB with the retained wire raised to match).
- Review by reading of `run_original_effect` (unit root): drives `with_original_effect` inside a genuine `OriginalWorkFixture` turn like the framework's own retained-work tests; heap `measure` assertions now sit INSIDE the effect so the fixture's turn machinery does not count. `FixtureUiArena::admit()` is per-thread, joins an arena the thread already holds and is what the sibling plugins call at the top of each panel test; it adds nothing if the app fixture already opened one.
- Edited since last compile (uncompiled): arena admits in rendered_scene + import_and_progress tests, `run_original_effect` + heap measure reorder in geometry-media tests, construct-query `node_property`, sparse media diff, cad-config keyword attrs, fixture path rebasing, mutations test flips.

## Layout change by another agent (a794b7375be72e7e6)
The editor lib no longer mounts `mod unit`, `import_and_progress`, `example`; they are now 4 test targets of semio-s-artifact-cad-cad-editor: cad_editor_commands, cad_editor_import, cad_editor_history, cad_editor_view (roots under editor/🧪️tests/🧩️suites/*/🦀️.rs, shared prelude in 🧪️tests/🧷️prelude/🦀️.rs; private seams via `pub mod testing`). My `extern crate self` mount and the `run_original_effect` helper in the old unit root may have moved; re-read before editing and re-check `fixture_path!` depth (+5 `../` was for the in-lib mount). Test filters in my queued commands (`--lib -- manifest ...`) must become `--test cad_editor_*` runs.
