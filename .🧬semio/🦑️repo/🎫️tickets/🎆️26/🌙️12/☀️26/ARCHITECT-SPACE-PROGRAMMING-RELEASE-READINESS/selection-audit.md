# Selection integration audit

The existing `program` domain and `entity` granularity identify both space rows and graph nodes by the same element ID. The table kit exposes `TablePicks`, `editable_table_window_row_picking`, and its pick-aware indexed matrix projection; bind the table to `ARCHITECT_APP_ID`, `ARCHITECT_INTERACTION_PROGRAM`, and `ARCHITECT_INTERACTION_GRANULARITY_ENTITY`, and assign each cell the stable element ID. Verify that editing inputs still commit independently of activation. `render_selectable` also supports row IDs and selected IDs, but is a separate table scene rather than the current editable windowed rows.

Full shared selection cannot currently be completed solely in Architect: graph `render` has no `InteractionView`, and `NodeGraphScene` has no interaction-domain field for the wrapper to stamp; its selection and hover remain defaults. The inspection panel also receives only `ProgramSnapshot` and therefore always renders a document summary. Both source files explicitly document these missing contracts. A framework-owned interaction projection into graph scenes and inspection rendering is needed for graph picks, selected highlighting, and a selection-aware inspector; do not mirror selection in app config.

The existing artifact tree already binds the framework `interactionSelect` verb to the same domain and is a useful reference. Exercise table-to-tree selection and input editing independently before extending the graph and inspector contracts.

## Spaces table selection implementation

The Spaces register now uses the existing pick-aware table matrix. Each visible cell names its space entity, with `program` domain and `entity` granularity; the table uses the same interaction as graph and document tree, without storing a second selection. The table ID, logical column offsets, editable actions, and `space-<entity-id>` draft keys remain stable. Selection rectangle handling deduplicates IDs across columns.

The shared browser interpreter prevents the default first mouse-down on an unfocused pickable input to focus and select it; placing the caret by mouse therefore requires a subsequent click. This is shared with the existing XLSX pickable table and requires a framework renderer change to eliminate.

`space-selection.json` covers two entities and four editable columns. The Bun test compared framework rectangle selection with Lodash `uniqBy` (1 pass); the focused Rust render/reordering test was added but not run while native capacity is reserved. Rustfmt parsed the edited Rust files successfully.

## First-click editable-cell focus

The React pickable-table cell used to prevent the first input mouse-down before programmatically focusing, which prevented native browser caret placement. The shared table now calls `tableWindowFocusPickV1`: a direct input press focuses without scrolling and keeps the browser default; margin and plain-cell presses preserve existing cancellation and focus behavior. Pick dispatch and keyboard handling remain in their existing paths. Native pointer dispatch sets focus and calls `begin_text_pointer` for the same press; its existing `native_table_cell_pick_preserves_input_focus` test confirms focus and selection dispatch, but native tests were not run during the capacity queue.

Changed files: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx`, new `📊️table-focus/🟦️.ts` and `📊️table-focus/🟦️.test.ts` under that Interpreter, its `🧪️tests/📊️table-picks/🟦️.tsx`, and `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks/🔣️.json`.

The focused Bun/Testing Library test passed four neutral fixture cases with 12 assertions. The shared source/fixture diff check passed. A separate synthetic headless Chromium harness imported the actual focus helper, clicked an initially unfocused input, observed caret index 3 and one pick, then typed `abcXdefghij`. This validates browser default focus and text insertion at the shared helper boundary; it is not an integrated Architect browser test and does not establish persisted document commits. No generated output was retained.
