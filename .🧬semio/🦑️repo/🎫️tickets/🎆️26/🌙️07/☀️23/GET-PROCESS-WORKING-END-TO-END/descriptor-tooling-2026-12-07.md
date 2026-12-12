# Descriptor Tooling, Oracle and Cad Wire Limit, 2026-12-07

Logs: `🗑️generated/dt-*.log`, `🗑️generated/dtest-*.log`. Runner: `descriptor-tests-run.sh` (one `-p` per invocation through `repo capacity run`).

## 1. Component descriptor regeneration

Root cause: the `workspace:components` target depends on `flow-plugin:graph-generate` and `stdio-plugin:composition-prepare*` (needed by `describe --all` for the flow and stdio compositions). That makes its admission scope 1573 owners (flow-plugin 843, stdio-plugin 644), and the default graph-size budget is 1000. Per-plugin describe could not run at all.

Fix: the admission budget schema is the repo's declared accounting place for exactly this ("declare a measured budget row"). Row added in
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🚪️admission/💰️budget/🧬️schema/🔣️.json`:
`{"project":"workspace","target":"components","owners":1650,"observedAtRefusal":1573}` (same shape as the existing `semio-hub-stdio-component:component` row).

Regeneration: `repo run workspace:components -- describe process-extension-metal process-extension-wood process-extension-concrete process-extension-robotic` (plugin ids are `process-extension-<name>`, not `metal`). Output: `rewrote 2 committed paths` for each of the four (`🛂️.descriptor.semio` and `🔣️.json`, written by the tool). The earlier wasm-bindgen refusal did not recur: the run's own dependency step ("Dependencies ready") provisions it.

Operational notes: a describe takes ~70 min cold (graph read ~10 min, wasm compile ~25 min, link per component); the capacity lane waited on another session's idle 6.6 GB cargo-growth reservation, so the run used `--memory=4000`.

## 2. catalog-json-oracle

Root cause: `semio-s-plugin-process-catalog-json-oracle` is its own Cargo workspace (listed in `✏️s/Cargo.toml` `exclude`), but its manifest was not registered in the Cargo profile constraint owners, so `cargoProfileConstraintsForOwnerV1` threw "Registered actual Cargo profile workspace owner required".

Fix: owner row `✏️s/🔌️plugins/🏭️process/🧩️extensions/🧪️tests/🔬️catalog-json/📦️packages/🦀️rust/Cargo.toml: "isolated"` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json` (239 owners, limit 512).

Result: builds and runs, `0 passed; 0 failed` (the crate is a library of shared helpers and holds no tests of its own), exit 0.

## 3. Cad plugin after the wire limit change (48 KiB to 512 KiB)

- Fixture `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json`: `rawWireBytes` 49152 to 524288. The cad TS test `typescript-package-commands` compares it against `CONTRIBUTIONS_COMMAND_RAW_WIRE_BYTES` (524_288) and would have refused.
- Build break independent of the limit: `semio-s-artifact-cad-cad-transformation` (split out of the inference crate) imports `linked_edit::wire_vertex_chain`, which was `pub(crate)`. Made it `pub` in `.../🧬️schema/💡️inferences/🔗️linked-edit/🦀️.rs`.
- Test compile breaks fixed so the editor suites build: `cad_editor_view_model` (`json!` of the pack-json macro cannot take a `serde_json::Value`; the point is now passed as three `f64`, in `.../✏️editor/🧪️tests/🔬️unit/👁️view-model/🦀️.rs`) and `cad_editor_panes` (missing `node_name` import in `.../✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs`).
- Wire-limit tests pass: `the_real_demonstrator_pack_is_admitted_by_the_registered_contributions_wire`, `the_shipped_cad_computer_pack_is_admitted_by_the_retained_config_envelope`, `a_contributed_cad_computer_pack_is_accepted_by_set_contributions`, `koordinator_plain_contributions_reach_the_host_lane`.
- 12 remaining failures, none about the wire limit (retained-turn / child-edit / UI-arena behaviour; log `🗑️generated/dtest-semio-s-artifact-cad-cad-editor.log`): commands-engagement 2 (`engagement_steps_are_window_state_until_the_one_committing_edit`: no child emit, `import_cad_file_action_imports_obj_by_extension`: parent snapshot moves), history-convergence 2 (`conflict_history_edits_end_to_end`, `documents_reload_identically`: ChildRootRetirements never reaches its terminal-empty witness), import-media 1 (`cad_media_pricing_retains_exact_source_through_progress_cancel_and_refusal`), import-progress 1 (`import_notices_match_the_fixture_and_fill_in_both_languages_from_the_fault`, 17 vs 15), panes 6 (`panels_artifact` x3: "UI arena descen..." UnsupportedOwner; `transform_tool` x3: committed gesture emits no child edit). Not investigated further; they sit in the in-flight cad child-edit/retained-turn work (many uncommitted cad files).
- Tool note: an in-place `sed -i` edit was not picked up by the source snapshot ("0 copied"); rewriting the file in place made the snapshot see it ("1 copied").

## Test counts

| Crate | Result |
|---|---|
| semio-s-plugin-process-metal-component | 1 passed / 0 failed (`descriptor_is_fresh`) |
| semio-s-plugin-process-wood-component | 1 / 0 |
| semio-s-plugin-process-concrete-component | 1 / 0 |
| semio-s-plugin-process-robotic-component | 1 / 0 |
| semio-s-plugin-process-catalog-json-oracle | 0 tests, builds and runs (exit 0) |
| semio-s-artifact-cad-cad-editor (`--no-fail-fast`, 14 test binaries) | 175 passed / 12 failed, see below |

## Tooling caveat

`repo cargo` reads a snapshot advanced from the replica journal and fully re-verified every 1800 s (`fullVerifySeconds`); an edit shows up as "N copied" only after the next verify, so each fix-and-retest cycle on a plain file edit can cost up to 30 min. Check the `Source snapshot ... (N copied ...)` line of the log before trusting a run.
