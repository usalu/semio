# Mixed-domain worksheet selection refresh

The framework's interaction dispatcher passes every touched domain to the editor's `interaction_scope` and uses its result before falling back to a full refresh. The XLSX sheet-domain branch requests a full refresh when another domain is touched, while the cell-domain branch requests only engagements even when another domain is present.

Further inspection shows this mixed input is not produced by the live XLSX dispatch: Select touches one named domain, whereas ClearSelection and SelectAll touch every declared domain, including worksheets, so the existing sheet branch already selects a full refresh. The proposed change and its fixture were removed; no live defect was established.
