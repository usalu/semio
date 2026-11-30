# Cad existing-child-edit path: status (NOTHING COMPILED OR RUN)

Every admitted run (`check -p semio-plugin-decl-emission --tests`, retained-audit, audit probe) sat in the heavy/light lock queue held by other agents' long runs (suite-history etc.) for over an hour. One retained-audit run did start: it exited 1 (fixture/source diverged, cause not yet isolated; `audit-probe.ts` in $T prints the failing clauses). Logs: `🗑️generated/ce-s*.log`.

## Steps
1. Generic batch capability: DONE in source, unchecked.
   - Model `✏️editor/🪆️child/🦀️.rs`: `SEMIO_MODEL_CHILD_APPLY_MUTATIONS`, `semio_model_mutation_batch_demand`, `admit_semio_model_mutation_batch`, `qualify_semio_model_prebuilt`.
   - Brep: new `✏️editor/🪆️child/🦀️.rs` (read + apply registrations, batch admit, `qualify_semio_brep_prebuilt`), mounted as `editor::child_editor` in the brep facade.
2. Pipeline returns per-pane leaves: DONE in source, unchecked. `cad_pane_leaves` / `CadPaneLeaves` in the transform tool; `cad_child_leaves_emit` is built on it. The emits stay unqualified; the work qualifies them (deviation: no per-tool leaf plumbing needed).
3. ONE generic work: WRITTEN, unchecked. `retained-command-tools/🪆️child-edit` `CadChildEditWork`: runs the pure reduce once, then per existing child (genesis brep births skipped) runs lookup, read cursor, qualification, take authority, attaches it with the new framework `ChildEmitPreparation::qualify_prebuilt` / `qualify_prebuilt_demand` (decl-emission, `🪢️batch`), re-arming fresh row owners per child (spent rows retired at close). Cancel, progress preview (en+de), retirement through the same ControlledRetirement close as add-object. `CadImportFileWork` embeds it. The staged original command is a descriptor (tool index), not the full command (import payloads are too large to clone).
   - Framework unit tests (refusals only: unfunded, no authority, foreign type, non-owned source) appended to plugin tests `🧩️composition/📨️emission/🦀️.rs` (runs in the tests-10 companion). The success path is covered only by the cad e2e tests.
4. Routing/fixture/audit: DONE in source. `CAD_RETAINED_CHILD_EDIT_TOOL_IDS` routes 11 tools in `build_tool_job`; fixture `childEditRoutes`/`ownChildRoutes`; TS audit checks (plus 6 hostile cases); Rust fixture test and lane-law test. retained-audit last result: exit 1 (see above), unverified after fixes.
5. Typed en+de refusals: DONE in source (`cad.child-edit.{pane-uncomposed,child-stale,authority-refused}`, notices table 15 entries, fixture JSON, test `child_edit_refusals_are_typed_and_fill_in_both_languages`).

New e2e test: `translate_across_two_panes_qualifies_every_touched_child` (commands suite).

## Open
Run in order: check decl-emission, model, brep, cad-transform, cad-editor `--tests`; the tests-10 plugin test target; retained-audit (admit.sh 512); `cad_editor_commands`. Expect compile fixes in `child-edit/🦀️.rs`.
