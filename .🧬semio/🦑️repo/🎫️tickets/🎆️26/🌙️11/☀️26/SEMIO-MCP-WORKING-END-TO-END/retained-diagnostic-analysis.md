# Retained Diagnostic Integration

The diagnostic owner currently implements fixed text and original, literal, and unsigned targets only. Authored fixtures require bounded copied part declarations, paged text targets and details, finite numeric rendering, list ownership and rendering, and incremental retirement. The selection index uses const declarations while the parts fixture passes a temporary vector, so the declaration must own bounded part metadata and cannot simply retain the caller's slice.

The sibling list implementation is being developed independently. Its agreed interface is `take_list_demand`, `take_list`, `len`, and `is_done`; it reexports the paged text view. The diagnostic owner and manifest still need to wire this module, and the fixed-string struct literals in existing tests must be updated when the declaration is extended. A name-only implementation would silently omit the required message content and violate the paid-work contract.

The diagnostic main source now contains a bounded copied part declaration, validation of part indices and count, and the number module declaration; its Cargo manifest adds the paged-text dependency. These are intermediate changes: the current cursor does not render parts and must not be shipped in this state. Target kinds, list custody, paid rendering and retirement remain to be implemented. No tests were run for these changes.
