# Inspector Simplify Diagnosis

The isolated fresh path run recorded one selected layer and rendered node coordinate inputs, but no simplify input. Production `properties/🦀️.rs` creates `drawing-inspector.path.simplify` as a direct child of the `drawing-inspector.path` tree section. The renderer `🌳️tree-walk/🟦️.ts::collectTreeItems` accepts only `treeItem` records as section children; `collectTreeItemControls` mounts input controls only inside tree items. Thus the current serialization-only assertion passes although the control never reaches the DOM. The section uses the fixed `section` method and `default_open=true`, so `TreeWindows` row budget does not explain the missing input. The journey attempt to locate a section with `data-ui-node-key` does not match the section DOM contract and is not a fix.

A second independent defect prevents the input action once mounted. `args-bridge/🦀️.rs::override_edit` handles `editPath` coordinate values but rejects `simplify`. The commit supplies a top-level `value` and the bridge must parse a finite number and replace `edit.tolerance`.

## Focused changes

In the path branch, wrap the input in a `ui::tree_item(ui::Label(text(labels.simplify_tolerance.as_str())?))` with id `drawing-inspector.path.simplify.row`, `try_child(simplify)`, and `try_build()`, and push that row into the section. Follow the existing numeric fill row pattern.

In `override_edit`, include `("editPath", Some("simplify"), value)` in the finite-number arm and select `tolerance` as the field for `simplify`, `offset` for `addStop`, and `value` otherwise.

Strengthen `node_mode_and_simplification_controls_dispatch_semantic_edits` by parsing the projected JSON and inspecting section → tree item → input hierarchy, including component types and localized input label. Existing `inspector_input_rows` can check the parent key, but also assert the parent type is `treeItem` and that the row is under the path section. Add an args bridge test for a string `50`, assert the typed `PathEdit::Simplify { tolerance: 50.0 }`, and reject non-finite text. Run the existing isolated browser journey after mounting a rebuilt component to verify visible control, action, result and undo; this is not yet verified.

No production files were modified during this diagnosis.

## Prepared patch and verification

`inspector-simplify.patch` is a unified patch against the SHA-256 source bases in `inspector-simplify-bases.sha256`. It includes a language-neutral action fixture, a localized hierarchy regression, and action decoder tests for default tolerance, string input and invalid/non-finite values. Verify the base hashes and review the current source before applying, because the shared worktree changes concurrently. No source was modified and the patch has not been tested.

After guarded application, run:

```sh
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-draw-drawing-editor-interaction-tests node_mode_and_simplification_controls_dispatch_semantic_edits
repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-draw-drawing-editor-tests-2 args_bridge_tests
```

`repo test-file --dry-run` could not verify the two Cargo test targets by source path; the commands above use their companion crates. The browser journey still requires the rebuilt component and verifies the entire interaction and undo.
