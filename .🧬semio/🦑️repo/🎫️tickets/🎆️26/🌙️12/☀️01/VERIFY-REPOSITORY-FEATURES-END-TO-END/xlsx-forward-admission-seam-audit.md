# XLSX Forward Admission Seam Audit

The prepared handoff calls scoped_node_at_path, verifies the sheet-data index and invokes finish_array_formula_plan synchronously. That function clones the worksheet address and formula before prepare_cell_insertion. Verified placement skips the row and insertion searches and forward mode skips the whole-root clone. It still constructs the cell, path and sparse diff synchronously; input-sized strings, namespaces and path segments must be admitted and copied incrementally.

After insertion, plan_full_calculation(snapshot, true) calls properties, which resolves the workbook part and scans every workbook child; if a change is needed, SetCalculationProperties::plan calls properties again. Namespace resolution, cloning the existing calcPr node and its attributes also need bounded handling. A cursor that counts workbook children but calls existing unbounded namespace helpers or clones the node per child does not prove bounded work. Sharing a verified scan would need to preserve duplicate detection and error order.

No prototype or parity test was completed. This source inspection does not establish a bound, storage accounting, cancellation, retirement, or output parity. No product file was edited. Repository tool execution waited for machine capacity during inspection; the queued repository search was cancelled.
