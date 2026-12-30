# Large group editor identity

The typed group reference resolver checks exact IDs first, then unique codes and names; an empty reference clears the parent and duplicate names are ambiguous. The editable table cell's presentation is painted while idle and its canonical value starts the edit.

The register now supplies the assigned parent ID as the editable value, retaining the group name as presentation and falling back to its ID for a blank or missing name. Name and code entry still uses the existing resolver. The small-menu read-only preview also identifies unnamed groups by ID.

The language-neutral fixture `group-identity.json` covers 31 groups, duplicate and blank names, no parent, and ID/code/name lookup. A Rust regression consumes it, checks cell values and presentation, verifies resolver behavior and renders the large-menu register. Independent Python and Node fixture checks passed.

Native Rust compilation and the regression were not run because the coordinator reserved the current frozen cut for the native build and requested low-memory independent checks only. An attempted rustfmt parse was canceled after the tool registry queued it behind capacity reservations. The regression and build still require execution on the updated source cut.
