# 🩹 Lane BRK: Repair Crates Migrated to Current Product APIs

## Done
Per crate (check = `repo cargo -- check --keep-going --tests -p <crate>` from the crate's own workspace root):

- flow-flow, flow-flow-mutations, command-retirement-tests, editor, editor-leaves, editor-publication, editor-retained, unit-tests, viewer: check green. Cause: `flow_host_with_session` now takes a `StepContext`; new product constructor `flow_host_with_session_cold` (no history Work lent) for probe/layout hosts; `FlowEvalWindowTickLatch.fresh` added. Files: flow `🚦️eval-status/🦀️.rs`, flow package re-export, flow editor `🖥️host/🦀️.rs` + 8 editor files (unused import), `🧪️envelope.rs`.
- gismap-tests, gismap-inferences, gismap-windows: check green. Cause: close helper now `semio_plugin::close_cold_to_terminal`. File: gismap `🏠️host/🧰️owned/🧪️tests/🔬️unit/🦀️.rs`.
- equation, equation-inferences, equation-leaf-tests, equation-mutations: check green. Causes: sparse `EquationDiff`, `apply_diff_cold` by value, sqlite snapshot codec outcome API (moved to `original-snapshot-owners` helper), restored `semio_plugin::app::node_drag_history` re-export (product `🔌️plugin/🦀️.rs`). 7 equation test files.
- fem-2d-editor-result-commands: check green. Cause: needs `testkit` feature for `Fem2dSnapshotRetiring` (Cargo.toml).
- docx test-oracle: check green. Cause: private `OContentTypes` (`pub(super)`), `test_support` alias in demo test.
- csv-mutations: check green (csv demo test alias fixed).
- procedural-retained-source: check green (Cargo.toml dev-dep `semio-framework-job/testkit`).
- sequence-editor, sequence-tests, sequence-v1, sequence (main): check green (seqB + seqD rc=0). Causes: `command_from_action` 3 args, `view_state` Arc, `register_child` identity, DagHost sub-structs, sqlite codec helper, `io()` on ArtifactEditor, dev-deps json and value-native-owned.
- procedural-2d-model: lib test errors fixed (`ColdMutationDiff::absorb`, `ColdDiffAlgebra::inverse`); last check showed no model error. generation2d/3d `flow_host_with_session_cold` migrated.
- gisterrain-inferences: `serde(deny_unknown_fields)` added to `ImportedMap`/`ImportedProperty` (product schema fix); lib now compiles.

## Verified by
check rc=0 for the groups above (logs were in the deleted scratch folder). Tests run: only flow-flow-mutations `test`, which compiled and ran: 1 passed, 3 FAILED (`original_composed_scene_alias...`, `original_composed_source_refuses_distinct_real_callers...`: assertion `turn + 1 < 200`; `original_child_node_fields...`: "node neuron exhausted original opportunity"). Runtime fuel/custody failures, not fixed.

## Not done
- No test run for any crate other than flow-flow-mutations; "closable" below means the TEST-BUILD (check --tests) is green, nothing more.
- flow-flow-mutations: build green, 3 tests red (above); excluded from closable.
- procedural-2d-host: check still red, 12 errors in `🧪️tests/🔬️retained-authority-laws/🦀️.rs` (old retained-session API: `close_step`/`reserve_retained_allocation` need an effect arg, `close_with_self_funded_context` removed, `RetainedWorkPoll`). Cargo.toml dev-deps (job testkit, mutations testkit) added. Needs rewrite.
- csv-io-registry: 50 errors, old `original_native_caller!` harness in sqlite snapshot tests and 5-arg `begin_document_archive_load` in editor unit tests; needs rewrite onto the helper crate.
- gisterrain-editor (30 errors: `Gis3dApp` snapshot/trait bounds, `artifact` module, `HISTORY`), gisterrain-operations (1 mismatch at binary mutations unit test:90), gisterrain-relocated-engine-tests (5 errors: viewer/editor config tests): not migrated.
- flow-brep-tests and wfc-engine-job: not in result-swp.md, not examined. xlsx-blocked crates: lane XLS.

closable: 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-COMMAND-RETIREMENT-TESTS-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-LEAVES-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-PUBLICATION-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-RETAINED-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-UNIT-TESTS-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-VIEWER-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISMAP-INFERENCES-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISMAP-TESTS-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISMAP-WINDOWS-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-INFERENCES-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-LEAF-TESTS-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-MUTATIONS-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-EDITOR-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-TESTS-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-V1-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-PROCEDURAL-RETAINED-SOURCE-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-STDIO-CSV-MUTATIONS-TEST-BUILD, 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FEM-2D-EDITOR-RESULT-COMMANDS-TEST-BUILD, 26/12/08/REPAIR-SEMIO-S-ARTIFACT-STDIO-DOCX-TEST-ORACLE-WASM-BUILD
