# SWP: Repair Ticket Compile Sweep (wave 12/13)

Method: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --keep-going -p ... --tests`, run per Cargo workspace (the semio-s-* crates live in separate per-artifact workspaces, run from the workspace root; the root workspace does not contain them). No cargo ran between FLIGHT n started and LANDED. Verdicts: fixed = check rc=0; broken = crate itself failed to compile; blocked-by-dependency = crate not built because a sibling/dependency failed (unverified, stays open). Environmental hiccup: one run lost its build dir (`.cache/b/r/m/u/l/...` vanished mid-run, wasm-parser/receiving-frame write errors); grid2d-v1 re-run clean.

## Extras requested by coordinator

- `check -p semio-os-flow-host-laws --tests`: first run E0063 missing field `fresh` in `FlowEvalWindowTickLatch` (4 initializers in two test files). Fixed: added `fresh:false` (old semantics). Re-run rc=0. Files: `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📤️publication/🧵️work/🧪️tests/🦀️.rs`, `.../🖥️host/🧹️retirement/🧪️tests/🧹️retirement/🦀️.rs`.
- `test -p semio-renderer-wgpu-engine-attach-tests-2`: still 81 pass / 4 fail (engine_canvas::node_graph_attach_tests::{graph_viewport_exit_preserves_newer_local_hover, node_graph_window_attaches_the_flow_engine_and_paints_a_non_empty_draw_list, pointer_down_on_a_node_emits_the_graph_domain_selection_react_dispatches}, engine_canvas::populated_flow_surface_closes_history_and_cache_before_slot_reuse). Panic: `cannot access a Thread Local Storage value during or after destruction: AccessError` and `Option::unwrap()` on None. Product behavior, not test drift; not fixed.

## Table

| ticket id | crate | verdict | evidence / first error | files changed |
|---|---|---|---|---|
| 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPLICA-GIT-WASM-BUILD | semio-framework-replica-git | fixed (native) | native check --tests rc=0; wasm32 target not run on this host, source fix confirmed by ART2 | none |
| 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPO-CACHE-STATUS-WASM-BUILD | semio-framework-repo-cache-status | fixed (native) | native check --tests rc=0; wasm32 target not run on this host, source fix confirmed by ART2 | none |
| 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPO-LAUNCHER-WORKSPACES-WASM-BUILD | semio-framework-repo-launcher-workspaces | fixed (native) | native check --tests rc=0; wasm32 target not run on this host, source fix confirmed by ART2 | none |
| 26/12/08/REPAIR-SEMIO-OS-STORE-DURABLE-GROUP-TESTS-TEST-BUILD | semio-os-store-durable-group-tests | lane-owned | skipped, owned by lane | none |
| 26/12/08/REPAIR-SEMIO-RENDERER-WGPU-ENGINE-ATTACH-TEST-BUILD | semio-renderer-wgpu-engine-attach | fixed | check -p --tests rc=0 | none |
| 26/12/08/REPAIR-SEMIO-RENDERER-WGPU-SHELL-WINDOWS-TEST-BUILD | semio-renderer-wgpu-shell-windows | fixed | check -p --tests rc=0 | none |
| 26/12/08/REPAIR-SEMIO-S-ARTIFACT-PROCEDURAL-2D-HOST-TEST-BUILD | semio-s-artifact-procedural-2d-host | blocked-by-dependency (unverified) | E0061 3 args supplied, 4 expected (generation2d lib.rs:96, via sibling semio-s-artifact-procedural-2d-model) | none |
| 26/12/08/REPAIR-SEMIO-S-ARTIFACT-STDIO-BCF-TEST-ORACLE-WASM-BUILD | semio-s-artifact-stdio-bcf-test-oracle | fixed | check -p --tests rc=0 | none |
| 26/12/08/REPAIR-SEMIO-S-ARTIFACT-STDIO-DOCX-TEST-ORACLE-WASM-BUILD | semio-s-artifact-stdio-docx-test-oracle | broken | private type OContentTypes used from ecma-376 base oracles forward-inverse-and-routing:98 | none |
| 26/12/08/REPAIR-SEMIO-S-SPATIAL-KERNEL-SEMIO-SESSION-TEST-BUILD | semio-s-spatial-kernel-semio-session | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-ANIMATE-PRESENTATION-MUTATIONS-TEST-BUILD | semio-s-artifact-animate-presentation-mutations | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-ANIMATE-PRESENTATION-TILE-GRID-TEST-BUILD | semio-s-artifact-animate-presentation-tile-grid | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-BIM-MODEL-INFERENCES-TEST-BUILD | semio-s-artifact-bim-model-inferences | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-DEMONSTRATOR-PLAYGROUND-TEST-BUILD | semio-s-artifact-demonstrator-playground | blocked-by-dependency (unverified) | blocked: dep xlsx crates broken (missing range-expression.rs/cursor.rs; RetainedMutationPreparation lacks decision_item_demand/inverse_item_demand) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-DEMONSTRATOR-PLAYGROUND-EDITOR-TEST-BUILD | semio-s-artifact-demonstrator-playground-editor | blocked-by-dependency (unverified) | blocked: dep xlsx crates broken (missing range-expression.rs/cursor.rs; RetainedMutationPreparation lacks decision_item_demand/inverse_item_demand) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FEM-2D-EDITOR-RESULT-COMMANDS-TEST-BUILD | semio-s-artifact-fem-2d-editor-result-commands | broken | E0433 Fem2dSnapshotRetiring not found in snapshot (set-result-display tests/unit:19) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-TEST-BUILD | semio-s-artifact-flow-flow | blocked-by-dependency (unverified) | E0061 flow_host_with_session now takes 4 args (new cx: &StepContext), caller editor/host:66 passes 3 (FLH signature change; test caller needs a StepContext) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-COMMAND-RETIREMENT-TESTS-TEST-BUILD | semio-s-artifact-flow-flow-command-retirement-tests | blocked-by-dependency (unverified) | E0061 flow_host_with_session now takes 4 args (new cx: &StepContext), caller editor/host:66 passes 3 (FLH signature change; test caller needs a StepContext) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-TEST-BUILD | semio-s-artifact-flow-flow-editor | blocked-by-dependency (unverified) | E0061 flow_host_with_session now takes 4 args (new cx: &StepContext), caller editor/host:66 passes 3 (FLH signature change; test caller needs a StepContext) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-LEAVES-TEST-BUILD | semio-s-artifact-flow-flow-editor-leaves | blocked-by-dependency (unverified) | E0061 flow_host_with_session now takes 4 args (new cx: &StepContext), caller editor/host:66 passes 3 (FLH signature change; test caller needs a StepContext) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-PUBLICATION-TEST-BUILD | semio-s-artifact-flow-flow-editor-publication | blocked-by-dependency (unverified) | E0061 flow_host_with_session now takes 4 args (new cx: &StepContext), caller editor/host:66 passes 3 (FLH signature change; test caller needs a StepContext) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-EDITOR-RETAINED-TEST-BUILD | semio-s-artifact-flow-flow-editor-retained | blocked-by-dependency (unverified) | E0061 flow_host_with_session now takes 4 args (new cx: &StepContext), caller editor/host:66 passes 3 (FLH signature change; test caller needs a StepContext) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-MUTATIONS-TEST-BUILD | semio-s-artifact-flow-flow-mutations | broken | E0061 flow_host_with_session now takes 4 args (new cx: &StepContext), caller editor/host:66 passes 3 (FLH signature change; test caller needs a StepContext) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-UNIT-TESTS-TEST-BUILD | semio-s-artifact-flow-flow-unit-tests | blocked-by-dependency (unverified) | E0061 flow_host_with_session now takes 4 args (new cx: &StepContext), caller editor/host:66 passes 3 (FLH signature change; test caller needs a StepContext) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-FLOW-FLOW-VIEWER-TEST-BUILD | semio-s-artifact-flow-flow-viewer | blocked-by-dependency (unverified) | blocked by flow-flow-mutations (same E0061 editor/host:66) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISMAP-INFERENCES-TEST-BUILD | semio-s-artifact-gis-gismap-inferences | blocked-by-dependency (unverified) | E0308 disposer.close_step(&mut candidate, grant): expects &mut RetainedAllocationEffect, got RetainedCloneGrant (host/owned tests:179) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISMAP-TESTS-TEST-BUILD | semio-s-artifact-gis-gismap-tests | broken | E0308 disposer.close_step(&mut candidate, grant): expects &mut RetainedAllocationEffect, got RetainedCloneGrant (host/owned tests:179) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISMAP-WINDOWS-TEST-BUILD | semio-s-artifact-gis-gismap-windows | blocked-by-dependency (unverified) | E0308 disposer.close_step(&mut candidate, grant): expects &mut RetainedAllocationEffect, got RetainedCloneGrant (host/owned tests:179) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISTERRAIN-EDITOR-TEST-BUILD | semio-s-artifact-gis-gisterrain-editor | blocked-by-dependency (unverified) | blocked: gisterrain-inferences ImportedMap lacks matching #[serde(deny_unknown_fields)] vs #[value(...)], E0277 ImportedMap: ToValue | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISTERRAIN-OPERATIONS-TEST-BUILD | semio-s-artifact-gis-gisterrain-operations | blocked-by-dependency (unverified) | blocked: gisterrain-inferences ImportedMap lacks matching #[serde(deny_unknown_fields)] vs #[value(...)], E0277 ImportedMap: ToValue | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-GIS-GISTERRAIN-RELOCATED-ENGINE-TESTS-TEST-BUILD | semio-s-artifact-gis-gisterrain-relocated-engine-tests | blocked-by-dependency (unverified) | blocked: gisterrain-inferences ImportedMap lacks matching #[serde(deny_unknown_fields)] vs #[value(...)], E0277 ImportedMap: ToValue | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-TEST-BUILD | semio-s-artifact-mathematical-equation | broken | E0433 node_drag_history missing in app; E0277 &EquationDiff: ColdMutationDiff; E0609 no field notation/results on EquationDiff | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-INFERENCES-TEST-BUILD | semio-s-artifact-mathematical-equation-inferences | blocked-by-dependency (unverified) | E0433 node_drag_history missing in app; E0277 &EquationDiff: ColdMutationDiff; E0609 no field notation/results on EquationDiff | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-LEAF-TESTS-TEST-BUILD | semio-s-artifact-mathematical-equation-leaf-tests | broken | E0433 node_drag_history missing in app; E0277 &EquationDiff: ColdMutationDiff; E0609 no field notation/results on EquationDiff | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-MATHEMATICAL-EQUATION-MUTATIONS-TEST-BUILD | semio-s-artifact-mathematical-equation-mutations | broken | E0433 node_drag_history missing in app; E0277 &EquationDiff: ColdMutationDiff; E0609 no field notation/results on EquationDiff | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-CONNECTIONS-TEST-BUILD | semio-s-artifact-norm-en1993-mut-connections | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-FIRE-FATIGUE-TEST-BUILD | semio-s-artifact-norm-en1993-mut-fire-fatigue | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-TEST-BUILD | semio-s-artifact-norm-en1993-mut-joint | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-ACTIONS-TEST-BUILD | semio-s-artifact-norm-en1993-mut-joint-actions | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-BEAM-MORE-TEST-BUILD | semio-s-artifact-norm-en1993-mut-joint-beam-more | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-CATEGORY-TEST-BUILD | semio-s-artifact-norm-en1993-mut-joint-category | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-ROW-TEST-BUILD | semio-s-artifact-norm-en1993-mut-joint-row | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-PARAM-SECTION-TEST-BUILD | semio-s-artifact-norm-en1993-mut-param-section | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-PROCEDURAL-2D-HOST-TEST-BUILD | semio-s-artifact-procedural-2d-host | blocked-by-dependency (unverified) | E0061 3 args supplied, 4 expected (generation2d lib.rs:96, via sibling semio-s-artifact-procedural-2d-model) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-PROCEDURAL-RETAINED-SOURCE-TEST-BUILD | semio-s-artifact-procedural-retained-source | broken | E0432 semio_framework_job::OriginalJobFixtureCaller unresolved (flow-source/caller:2) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-TEST-BUILD | semio-s-artifact-sequence-sequence | broken | E0433 crate json / semio_framework_value_native_owned missing in sequence tests; E0308 wrong args (commands/example tests:35) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-EDITOR-TEST-BUILD | semio-s-artifact-sequence-sequence-editor | broken | E0433 crate json / semio_framework_value_native_owned missing in sequence tests; E0308 wrong args (commands/example tests:35) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-TESTS-TEST-BUILD | semio-s-artifact-sequence-sequence-tests | broken | E0433 crate json / semio_framework_value_native_owned missing in sequence tests; E0308 wrong args (commands/example tests:35) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SEQUENCE-SEQUENCE-V1-TEST-BUILD | semio-s-artifact-sequence-sequence-v1 | broken | E0433 crate json / semio_framework_value_native_owned missing in sequence tests; E0308 wrong args (commands/example tests:35) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-ANY-TEST-BUILD | semio-s-artifact-shooting-shooting-mut-any | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-ANY-2-TEST-BUILD | semio-s-artifact-shooting-shooting-mut-any-2 | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-ANY-3-TEST-BUILD | semio-s-artifact-shooting-shooting-mut-any-3 | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-FAMILY-TEST-BUILD | semio-s-artifact-shooting-shooting-mut-family | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUTATIONS-TEST-BUILD | semio-s-artifact-shooting-shooting-mutations | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-SCHEMA-TEST-BUILD | semio-s-artifact-shooting-shooting-schema | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-TESTS-DIMS-SUN-TEST-BUILD | semio-s-artifact-shooting-shooting-tests-dims-sun | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-STDIO-CSV-IO-REGISTRY-TEST-BUILD | semio-s-artifact-stdio-csv-io-registry | broken | E0433 test_support missing; E0061 6 args vs 5 (sqlite snapshot tests:79) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-STDIO-CSV-MUTATIONS-TEST-BUILD | semio-s-artifact-stdio-csv-mutations | broken | E0433 test_support missing; E0061 6 args vs 5 (sqlite snapshot tests:79) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-VCS-VCS-TEST-BUILD | semio-s-artifact-vcs-vcs | blocked-by-dependency (unverified) | blocked: xlsx base crates broken (same as playground) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-VCS-VCS-EDITOR-UNIT-TESTS-TEST-BUILD | semio-s-artifact-vcs-vcs-editor-unit-tests | blocked-by-dependency (unverified) | blocked: xlsx base crates broken (same as playground) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-VCS-VCS-SCHEMA-TEST-BUILD | semio-s-artifact-vcs-vcs-schema | blocked-by-dependency (unverified) | blocked: xlsx base crates broken (same as playground) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-VCS-VCS-TESTS-TEST-BUILD | semio-s-artifact-vcs-vcs-tests | blocked-by-dependency (unverified) | blocked: xlsx base crates broken (same as playground) | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-2D-MUTATIONS-TEST-BUILD | semio-s-artifact-wfc-2d-mutations | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-2D-PIN-SLOT-TEST-BUILD | semio-s-artifact-wfc-2d-pin-slot | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-2D-TESTS-TEST-BUILD | semio-s-artifact-wfc-2d-tests | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-3D-MUTATIONS-TEST-BUILD | semio-s-artifact-wfc-3d-mutations | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-3D-SET-SLOT-POSITIONS-TEST-BUILD | semio-s-artifact-wfc-3d-set-slot-positions | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-3D-TESTS-TEST-BUILD | semio-s-artifact-wfc-3d-tests | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-BITMAP-FILL-TEST-BUILD | semio-s-artifact-wfc-bitmap-fill | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-BITMAP-SCHEMA-TEST-BUILD | semio-s-artifact-wfc-bitmap-schema | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-BITMAP-TESTS-SHRINKS-OUTPUT-PIN-TEST-BUILD | semio-s-artifact-wfc-bitmap-tests-shrinks-output-pin | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-GRID2D-V1-TEST-BUILD | semio-s-artifact-wfc-grid2d-v1 | fixed | check --tests rc=0 after fix | fill tool test unit 🦀️.rs: qualified semio_framework_tool_run::TOOL_RUN_ARG_WINDOW_ID |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-INFERENCES-TEST-BUILD | semio-s-artifact-writer-writer-inferences | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-OPERATIONS-TEST-BUILD | semio-s-artifact-writer-writer-operations | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-RENAME-WRITER-TEST-BUILD | semio-s-artifact-writer-writer-rename-writer | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-TESTS-2-TEST-BUILD | semio-s-artifact-writer-writer-tests-2 | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-V1-TEST-BUILD | semio-s-artifact-writer-writer-v1 | fixed | check -p --tests rc=0 | none |
| 26/12/09/REPAIR-SEMIO-S-PLUGIN-FLOW-BREP-TESTS-TEST-BUILD | semio-s-plugin-flow-brep-tests | broken | E0433 OriginalFixtureCaller not in app; semio_os_kernel unresolved; E0425 owned_retirement missing in value::retirement | none |
| 26/12/09/REPAIR-SEMIO-S-PLUGIN-WFC-ENGINE-JOB-TEST-BUILD | semio-s-plugin-wfc-engine-job | broken | E0425/E0433 InteractiveJobCloseStep missing (job/publication tests:39) | none |
| 26/12/09/REPAIR-SEMIO-S-SPATIAL-KERNEL-SEMIO-SESSION-TEST-BUILD | semio-s-spatial-kernel-semio-session | fixed | check -p --tests rc=0 | none |
| 26/12/10/REPAIR-SEMIO-S-ARTIFACT-PROCESS-PROCESS3D-VIEWER-TEST-BUILD | semio-s-artifact-process-process3d-viewer | fixed | check -p --tests rc=0 | none |
| 26/12/12/REPAIR-SEMIO-FRAMEWORK-NATIVE-STORAGE-VERIFICATION-TEST-BUILD | semio-framework-native-storage-verification | fixed | check --tests rc=0 | none |
| 26/12/12/REPAIR-SEMIO-OS-FLOW-DRAWING-TEST-BUILD | semio-os-flow-drawing | fixed | check --tests rc=0 | none |
| 26/12/12/REPAIR-SEMIO-OS-FLOW-HOST-TEST-BUILD | semio-os-flow-host | lane-owned | skipped, owned by lane | none |
| 26/12/12/REPAIR-SEMIO-OS-FLOW-VCS-TEST-BUILD | semio-os-flow-vcs | fixed | check --tests rc=0 | none |
| 26/12/12/REPAIR-SEMIO-OS-MCP-DISPATCH-TEST-BUILD | semio-os-mcp-dispatch | fixed | check -p --tests rc=0 | none |
| 26/12/12/REPAIR-SEMIO-OS-STORE-SYNC-TESTS-1-TEST-BUILD | semio-os-store-sync-tests-1 | fixed | check -p --tests rc=0 | none |
| 26/12/13/REPAIR-SEMIO-RENDERER-WGPU-ENGINE-ATTACH-TESTS-2-TEST-BUILD | semio-renderer-wgpu-engine-attach-tests-2 | broken (test run) | test: 81 pass 4 fail (node_graph_attach_tests x3, populated_flow_surface_closes_history_and_cache_before_slot_reuse): TLS AccessError "during or after destruction", Option::unwrap None; product behavior not test drift | none |

## Counts

88 tickets: fixed 47 (44 + 3 native-only WASM), broken 17 (16 + attach-tests-2), blocked-by-dependency 22, lane-owned 2 (flow-host, durable-group-tests). Two crates have duplicate tickets (procedural-2d-host x2, spatial-kernel-semio-session x2). No crate was obsolete: all 86 crates still exist in a Cargo workspace (73 in per-artifact workspaces under ✏️s).

Not fixed on purpose (not small test-only drift; product API in flux, owned by other lanes): flow editor (flow_host_with_session cx), gis (retained allocation effect), equation (EquationDiff), sequence, csv, docx oracle, procedural foundation (OriginalJobFixtureCaller), brep, wfc-engine-job (InteractiveJobCloseStep), fem results (Fem2dSnapshotRetiring), xlsx base (missing files; blocks playground, vcs). The 3 WASM tickets are green natively; the wasm32 target was not checked here.

closable:
- 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPLICA-GIT-WASM-BUILD
- 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPO-CACHE-STATUS-WASM-BUILD
- 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPO-LAUNCHER-WORKSPACES-WASM-BUILD
- 26/12/08/REPAIR-SEMIO-RENDERER-WGPU-ENGINE-ATTACH-TEST-BUILD
- 26/12/08/REPAIR-SEMIO-RENDERER-WGPU-SHELL-WINDOWS-TEST-BUILD
- 26/12/08/REPAIR-SEMIO-S-ARTIFACT-STDIO-BCF-TEST-ORACLE-WASM-BUILD
- 26/12/08/REPAIR-SEMIO-S-SPATIAL-KERNEL-SEMIO-SESSION-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-ANIMATE-PRESENTATION-MUTATIONS-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-ANIMATE-PRESENTATION-TILE-GRID-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-BIM-MODEL-INFERENCES-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-CONNECTIONS-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-FIRE-FATIGUE-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-ACTIONS-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-BEAM-MORE-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-CATEGORY-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-JOINT-ROW-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-NORM-EN1993-MUT-PARAM-SECTION-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-ANY-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-ANY-2-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-ANY-3-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUT-FAMILY-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-MUTATIONS-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-SCHEMA-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-SHOOTING-SHOOTING-TESTS-DIMS-SUN-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-2D-MUTATIONS-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-2D-PIN-SLOT-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-2D-TESTS-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-3D-MUTATIONS-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-3D-SET-SLOT-POSITIONS-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-3D-TESTS-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-BITMAP-FILL-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-BITMAP-SCHEMA-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-BITMAP-TESTS-SHRINKS-OUTPUT-PIN-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WFC-GRID2D-V1-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-INFERENCES-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-OPERATIONS-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-RENAME-WRITER-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-TESTS-2-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-ARTIFACT-WRITER-WRITER-V1-TEST-BUILD
- 26/12/09/REPAIR-SEMIO-S-SPATIAL-KERNEL-SEMIO-SESSION-TEST-BUILD
- 26/12/10/REPAIR-SEMIO-S-ARTIFACT-PROCESS-PROCESS3D-VIEWER-TEST-BUILD
- 26/12/12/REPAIR-SEMIO-FRAMEWORK-NATIVE-STORAGE-VERIFICATION-TEST-BUILD
- 26/12/12/REPAIR-SEMIO-OS-FLOW-DRAWING-TEST-BUILD
- 26/12/12/REPAIR-SEMIO-OS-FLOW-VCS-TEST-BUILD
- 26/12/12/REPAIR-SEMIO-OS-MCP-DISPATCH-TEST-BUILD
- 26/12/12/REPAIR-SEMIO-OS-STORE-SYNC-TESTS-1-TEST-BUILD
