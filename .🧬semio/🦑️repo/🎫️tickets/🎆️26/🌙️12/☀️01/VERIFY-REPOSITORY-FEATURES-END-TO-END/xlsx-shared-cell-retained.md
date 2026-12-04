# Retained shared-string cell replacement

The original cell revision includes the referenced shared-string entry. `StoreCellSource` currently rejects that shape before authorizing a coordinate. It must remain closed until the completed, authenticated revision proof is connected to its source identity and paid scratch lifecycle.

The original cell interpreter recognizes a shared-string index as `XlsxCellValue::SharedString`; the numeric replacement layout recognizes the original `t="s"` attribute. The inverse already stages the original XML node, preserving the original index. These changes do not authorize a shared-string selection by themselves.

`audit-xlsx-shared-cell-selection.py` compiles the actual interpreter and layout against an accepted shaped location, including reconstructed and authored paths. `audit-xlsx-shared-cell-replacement-oracle.py` uses XlsxWriter, OpenPyXL, ZIP and XML to validate a numeric edit, restoration of the original cell, and byte-identical shared-string data. `audit-xlsx-shared-original-revision.py` drives the actual replacement revision cursor with the same original node in both positions, including a shaped shared-string suffix, cancellation cuts and source identity checks. All three pass. The latter is not a native Store integration test.

Next the provisional source must project the exact worksheet and cell under the original snapshot, connect `ReplacementCellRevision` and paid `RevisionScratch` buffers before selection acceptance, compare the authenticated token with the original revision, and retire each owner on cancellation. A completed mounted Store undo/redo test remains necessary.
