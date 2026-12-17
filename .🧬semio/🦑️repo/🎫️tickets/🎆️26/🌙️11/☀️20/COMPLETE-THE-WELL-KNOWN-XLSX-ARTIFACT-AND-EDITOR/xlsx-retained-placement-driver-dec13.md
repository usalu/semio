# XLSX retained placement driver

December 13, 2026 at 19:13 Europe/Berlin.

The staged forward driver now binds one original worksheet scanner to the accepted draft, snapshot, sheetData, Store issuer, and resident scheduler. It holds a logical target across the original-row boundary, keeps the physical payload index attached, and advances to the next target only after the scheduler accepted the current one. It accepts both the ordinary acknowledgement and the already-acknowledged empty-cell path. It then seals the original XML tail. The scalar witness and missing-row counter now look up values by original payload index, so a shuffled input retains its exact value custody.

Run `20261213T181154933Z-99109-069on7` passed 10 Rust tests. A shuffled 2D fixture exercised both existing-row and missing-row targets, empty acknowledgements, row lookahead, and underfunded retries. In that fixture the single scanner used 242, 2, 5, and 2 placement turns by logical ordinal. That measures the staged placement fixture alone. Run `20261213T181247714Z-426-ofwixc` passed nine shuffled-row tests. The row counter refused an incorrect physical mapping before changing its count. The XML reader and openpyxl independently confirmed B6, the two surrounding blanks, and the original A4 value.

The staged order reference preserves input indices and uses an allocation-free identity view for ordered input. Its three Rust checks and SQLite oracle passed. The shuffled fixture uses that reference. A production retained permutation still needs incremental admission, cancellation, and source binding before the outer Store owner can use it. [Order candidate](🗑️generated/store-array-logical-order)

The staged cold 2D test covers shuffled B2:C3, implicit siblings, both namespace profiles, and exact undo. Its independent XML fixture check passed. The actual cold planner test remains uncompiled and unrun under the hard disk floor. The production retained registration, full mounted acceptance, and performance matrix remain open. [Cold regression fixture](🗑️generated/array-2d-regression)
