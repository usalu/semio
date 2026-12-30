# Pane edit to Store map

## Existing cold edit

base/schema/diff/worksheet-cells/pane.rs exports PaneEdit::{FreezeTopRow,Unfreeze}, pane_view_revision and worksheet_pane_patch through worksheet-cells/🦀️.rs. The planner validates the worksheet identity, selects workbookViewId and a unique pane, checks a subtree revision, builds a forward XmlDiff and exact inverse, and returns None for a no-op. PanePatch::undo rechecks the post-view revision and the reconstructed original revision before returning its inverse. Limits are 64 XML parts, 16384 nodes, 2 MiB text and 512-byte part path; a missing sheetView, ambiguous view/pane, unsupported pane children, or stale revision refuses. pane-test.rs and pane-fixture.tsv exercise exact XML and stale inverse. This is a planner, not an XlsxMutation: only its unit test calls it today.

## Grid consumption

base/editor/modes/edit/windows/main/🦀️.rs render_sheet_grid resolves xlsx_worksheet_address and calls WorksheetPaneCursor::bounded_frozen_viewport(root,[0;32],0,4096); it passes frozen rows, columns and top-left scroll position to TableWindowKit::render_frozen_matrix_picking_prepared_initial_with_id. The viewer’s modes/view/windows/main/🦀️.rs uses the same cursor and view ID 0. Existing editor and viewer unit tests assert authored frozen props. A pane action must address the same logical sheet and view ID, obtain its current pane_view_revision, and allow re-projection after Store publication.

## Command and mutation wiring

The established command spine is editor/commands/🦀️.rs: XlsxEditorCommand, action_id, xlsx_native_edit_encoded_size, xlsx_native_edit_work_items, OpBinary encode/decode and the maximum tag check; editor/commands/📨️wire/🦀️.rs and commands/workbook.rs map action/arguments; editor/modes/edit/windows/main and workbook command definitions own localized action/bindings; editor/🦀️.rs xlsx_set_cell_command_emit and bounded_native_editing_editor registration produce the mutation. Strict and Transitional editor wrappers need their matching command routes. New enum variants require updating exhaustive matches and binary/wire tests.

A complete persisted operation needs a schema-first pane mutation and exact serializable inverse payload, registered in schema/mutations/🦀️.rs, its ColdMutationKind implementation and text/binary/history schema surfaces. Wrap PanePatch.document in an XlsxDiff XML-part modification as pane-test.rs does; inverse must retain the exact XML patch and after-view revision instead of reconstructing it from only the opposite gesture. The schema/diff/worksheet-cells crate depends on model and inferences but not the aggregate mutations crate, so the mutations crate can depend on that lower owner; do not make worksheet-cells depend on the mutation aggregate. Check package manifests and protocol codecs for any additional cycle.

## Real Store route

editor/store-preparation/packages/rust/🦀️.rs XlsxStoreSemantics::publication and ::replay route only uses_retained_package_preparation mutations to retained; all others use ColdMutationApplyFactory. schema/mutations/retained-relationship.rs routes relationship, content-type and calculation operations as retained; MoveSheet and RenameSheet select cold. Their command planner emits typed mutations and their cold canonical planners provide inverse, so a bounded pane mutation can use this existing Store route once registered. This establishes source routing, not that every workbook fits the Store’s admission/footprint or that a fresh release build has passed. Test mounted publication, stale source, undo/redo and strict/transitional re-render rather than relying on pane planner tests alone.
