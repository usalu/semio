# Worksheet Grid Lookup Audit

The shared grid resolves every occupied visible cell through `xlsx_cell_address`, which repeats workbook resolution and scans worksheet rows from the beginning. A single traversal with `visit_worksheet_cells` can collect only visible coordinates and their first physical paths, then `cell_address_in` can compute each existing revision. This temporary map requires no persistent duplicate state.

The traversal must retain the first matching path: `cell_path` returns the first duplicate, while the projected grid currently retains the last duplicate value. Position helpers support implicit coordinates, out-of-order elements, namespaces, and duplicate rows and cells. Worksheet projection already visits all cells and fails on malformed positions. Shared-string revision lookup remains a separate repeated traversal.

The exact visible ranges are private to `TableWindowKit::render_indexed_matrix_picking_with_id`. Its projection and capped row slice methods consume window reservations and budgets, so pre-querying them would alter behavior. Add a preparation callback directly after the kit computes both slices and pass its result to the row callback; the old method can delegate. Worksheet row numbers equal row ordinals plus one.

Tests should compare the batched paths and revisions against individual lookup for sparse explicit and implicit references, out-of-order and duplicate rows and cells, namespace variations, and shared strings. Inspect the first-path rule and bound the temporary map by visible cells; count traversal work instead of relying on wall-clock timing.
