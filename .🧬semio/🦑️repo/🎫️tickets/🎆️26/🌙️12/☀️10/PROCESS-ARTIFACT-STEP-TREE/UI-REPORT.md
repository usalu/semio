# Process3d editor UI report (PROCESS-ARTIFACT-STEP-TREE)

Status: implemented, NOT compiled or tested. Every `repo cargo check` run is stopped before the compiler by the source-boundary guard:
`Rust crate semio-s-artifact-process-process3d-model exceeds its source boundary: 26 of 32 files, 265382 of 262144 bytes`.
That crate belongs to the MODEL agent. It must be split or trimmed by about 3 KB before the editor crate can be checked. Expect a round of compile fixes afterwards. Likely spots:
- `ui::TreeItemBuilder`, `try_on` and `RowAction` exports.
- The `semio_plugin::tree_window_item` import.
- The `process_tree` and `processed_pieces` signatures.
- `ChangeStepInput` and `step_input_fault` / `step_order_fault` paths in `🪜️step`.

Suggested run (under `S=✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any`):
`repo capacity run --memory=7000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-editor --test process3d_panels_artifact` (also `process3d_piece_actions`, `process3d_workpiece_window`, `process3d_interaction_behavior`, `process3d_command_surface` family).

## What changed (all under `S/✏️editor` unless noted)
- **Artifact panel** (`📌️panels/🗿️artifact`): one nested windowed tree.
  - Row order: stock piece, step, attachment and output pieces, and so on. A "Detached" section holds steps whose input is missing.
  - Row ids are the raw piece, step and attachment ids. Every row is a `geometry` object target.
  - Icons per kind and state. Pending, missing input, failed and disabled show as description or dimming.
  - Piece labels are localized ("Stock", "Piece N"), with volume as description.
  - Leaf pieces accept `dropStep`, which re-parents a step (`change-step-input`).
  - `row_ids` and `structural_tree` (the fallback when the kernel fails) are exported.
- **Menus**: 10 new actions, registered in `app_commands!`, proofs, `PROCESS3D_BOUNDED_TOOL_IDS`, `PUBLICATION_CONTRACTS`, `command_from_action`, and the manifest (EN/DE labels, descriptions, destructive flags):
  - `selectPiece`, `isolatePiece`, `showAllPieces`
  - `cutPiece`, `drillPiece`, `attachPiece`
  - `renameStep`, `showStateAfterStep`, `insertStepBefore`, `deleteBranch`
  - Tree row menus and the viewport right-click menu share the same verbs (`process3d_context_menu_items` in `🦀️.rs`, driven by `surface.hits`, then the selection).
- **Delete step** is ONE history entry (`🧰️kit/🌳️piece-actions`, `🎮️commands/🌳️pieces`):
  - Consumers of the other outputs are deleted leaf-first with their subtrees, then the step itself.
  - The consumer of `#0` is then rebound to `step.input` via `change-step-input`.
  - This differs from DESIGN's order (rebind first). Rebinding first would be refused by `step_input_fault`, because the input would still be consumed by the step being deleted.
  - `removeStep`, `removeSelectedStep` and the delete/backspace keys all use it. `removeSelectedStep` also accepts an attachment selection.
  - The cursor is pulled back by the deleted steps before it.
- **Insert before** is delete s, create n, recreate s with input `n#0`, all in one edit.
- **Placement** (`AddStep`, the world click placement and the face drag) uses the selected free piece as `input`, else the end of the document.
- **Reorder drop**: `dropStep` onto a piece re-parents it. Onto a step it reorders only when `step_order_fault` stays clean.
- **Viewport** (`🎭️modes/✏️edit/🪟️windows/🪚️workpiece`):
  - Each leaf piece and attachment is its own mesh and instance, keyed by its id, from `processed_pieces`.
  - Selection, hover and picking resolve through `workpiece_target(shown_ids, id)`. A hovered step row highlights its input piece.
  - Isolate is the config field `isolated_piece` (view state, never a document event), with 5 schema twins. Config tests are added.
- **Inspection panel** now resolves any piece, step and attachment id.
- Notice `process3d.step.input-unavailable` added to the kit.

## Tests
- Rewritten: `📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs`. It covers nesting, detached, window laws, row targets and drop, menu verbs, show-all, and the cursor.
- New language-agnostic cases: `🧪️tests/🧫️fixtures/process-tree-ui.json`. It holds `deleteStep`, `deleteBranch` and `rows` cases.
  - `rows` is read by the artifact panel test `tree_rows_follow_the_shared_cases`.
  - `deleteStep` and `deleteBranch` are read by the new target `process3d_piece_actions` (`🧰️kit/🌳️piece-actions/🧪️tests/🔬️unit`, registered in `📦️packages/🦀️rust/Cargo.toml`).
- Config test `the_isolated_piece_is_view_state_in_the_config`.

## Not done / follow-ups
1. Compile and test (blocked, see above).
2. `✏️s/🔌️plugins/🏭️process/🧪️tests/👥️two-human/🟦️.ts` still reads the removed flat window `process3d-play-document.steps`. It must read step rows out of the nested `process3d-play-document.tree`.
3. Not re-checked after the redesign: command-surface tests, `🪜️timeline-drop` and the fixtures under `🧪️tests/🧫️fixtures` (the `🪜️timeline-drop.json` fixture, `workpiece-interaction.json` and others). Count the new action ids there. The workpiece unit tests still assume one mesh with id "processed".
4. The ground-click placement still uses the raw stock pose, with no per-piece pose.
5. Interaction tests for hover and selection through the tree were not added (they need the compile to be unblocked first).
