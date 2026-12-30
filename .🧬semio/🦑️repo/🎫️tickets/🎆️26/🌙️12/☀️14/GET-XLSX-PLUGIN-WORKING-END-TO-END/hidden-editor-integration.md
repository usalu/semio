# Editable hidden axes

The editable worksheet projects visible physical rows and columns into compact table ordinals while retaining physical worksheet keys, cell scopes, edit coordinates and source authority. Frozen counts, initial scrolling and keyboard end are projected. Find and Go To use a resumable original-root-bound point cursor; hidden destinations are refused and leave the selection intact. English notice: The cell is hidden. German: Die Zelle ist ausgeblendet. Find currently stops with a generic no-visible-match notice on a hidden first match rather than seeking a later match.

Interactive clipboard selection is checked against the current visible axes, and paste rectangles crossing a hidden axis are refused. Base, Strict and Transitional paste emission all call the shared authenticated helper. The shared placement contract now returns a clipboard error and the reserved clipboard caller propagates it before invoking paste. Implicit stale or hidden selection is refused; explicit placement and genuinely empty selection retain their defined A1 behavior. Forms and DWG retain their prior placement behavior through the new result type. Visibility projection in rendering and clipboard is synchronous over worksheet axis metadata. Unsorted axis metadata is conservatively refused by the paid point cursor even though the cold projection sorts it. Row headers still expose compact ordinals rather than physical row labels.

Actual-source native Rust scanner with real name, namespace, attribute and worksheet cursors passed neutral worksheet and independent openpyxl checks in run 20261227T153258542Z-54223-tiubuu. Tested physical A1, C3 and C40 mapping, hidden B1/B2, and default-hidden row overrides. Native probe uses a minimal XML host, not the full application.

Cargo laws registered but not yet executed (group by package and target):

- semio-s-artifact-stdio-xlsx-base, --lib: editable_grid_compacts_hidden_axes_and_keeps_physical_edit_authority; retained_visibility_maps_physical_points_and_refuses_hidden_cells.
- semio-s-artifact-stdio-xlsx, --test clipboard_laws: compact_pick_authority_matches_current_visible_axes; paste_refuses_hidden_destination_cells.

First-hop source review confirms selected_columns accepts physical usize columns, visit_coordinates accepts physical usize axes, clipboard helper and worksheet key are exported across the integration-test boundary, XML snapshot parser returns the worksheet document type, and all three editor profiles use the same paste_active signature. This is source-level sanity, not a compiled cross-profile test. Browser journey remains unrun.

The additional clipboard_laws filter implicit_paste_refuses_stale_selection_without_losing_empty_default checks stale refusal and explicit and empty A1. The existing profile routing fixture now checks stale refusal and an empty-selection case across Base, Strict and Transitional, with calamine validation on successful cases. These Cargo tests remain unrun.

Native source extraction compiled the actual three profile paste_placement methods against a minimal shared-contract/import mock: run 20261227T154328625Z-46759-3w2lvl, script hidden-placement-shape.py. This verifies first-hop signatures and paths, not the complete crates or Store caller.
