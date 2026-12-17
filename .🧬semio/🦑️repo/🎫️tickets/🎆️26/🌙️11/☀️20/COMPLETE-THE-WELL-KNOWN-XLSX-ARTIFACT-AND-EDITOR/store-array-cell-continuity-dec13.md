# Preserving implicit cell coordinates in sparse XLSX paste

The staged continuity scan reads the original worksheet in physical order with the native XLSX cell cursor. It tracks prior original and resulting coordinates separately as selected cells are removed or inserted. If a surviving implicit cell would move, the scan holds its exact original path and coordinates and requests one explicit cell reference. Subsequent implicit cells remain in sequence after that reference. An explicit cell resets the sequence without an added attribute. Foreign XML siblings retain their physical positions.

The scan refuses a changed in-flight edit, substituted source root, mismatched original removal, stale anchor acknowledgement, or wrong sheetData path. The containing writer must apply and settle the anchor before acknowledging it. New rows and canonical empty-row pruning have their own worksheet-level requirements.

## Verification

Run `20261213T140523493Z-51772-zw9ll0` passed five focused tests. SQLite independently reproduced all 22 coordinate outcomes, including consecutive and leading removals, an explicit successor and insertion at a removed gap. The fixture mounted the native worksheet cursor and its coordinate routine. It checked the exact D4 position after clearing implicit B4 and C4 in Strict and Transitional source XML, with foreign siblings present.

openpyxl reopened an in-memory workbook package assembled from the proposed reference. D4 and E4 retained their values. In the control workbook without the explicit D4 reference, those same values appeared in B4 and C4. This verifies the spreadsheet address behavior. The Store dispatcher and private XML attribute commit remain outside the fixture.

## Remaining integration

The containing owner must authenticate the complete ordered edit stream, fund the scan actions, and apply the exact reference to the original private cell before its row vector shifts. The staged reference author produces the paid attribute diff. The indexed attribute commit must accept the Store's exact continuity proof and preserve all other XML. Shared-formula dependent materialization and canonical row pruning also need completed proof in the registered transaction before full paste, cancellation, undo and archive acceptance.

[Coordinate reproducer](🗑️generated/store-array-cell-continuity/verify.py) · [Native scan and openpyxl reproducer](🗑️generated/store-array-cell-continuity/verify-scan.py) · [Attribute author](store-implicit-cell-anchor-dec13.md)
