# Local 3-D references after sheet removal

A worksheet deletion now resolves the endpoints against the original workbook sheet inventory. When the deleted worksheet is an endpoint, the other endpoint is preserved and the deleted endpoint advances inward along the original interval. A one-sheet remainder is emitted as a single-sheet reference. A range with no surviving worksheet produces a reference error. Local ranges with untouched endpoints and external workbook qualifiers preserve their text.

The neutral fixture covers both endpoints, reversed ranges, a single survivor, a quoted survivor, removal of an interior sheet, a range with no surviving worksheet, and an external range next to a deleted local reference. An independent interval calculation on OpenPyXL formula tokens matched all eight expected rewrites, and OpenPyXL saved and reopened those formulas. The combined formula witness also passed the previous seven worksheet-local removal controls.

The typed mutation test uses the same eight cases. It applies the registered sheet-removal mutation and checks the formula and exact undo. It has not been run. The focused Rust harness completed successfully. It tested the current rewrite implementation against all 15 cases. The earlier baseline failed 13 of the same cases. The scoped source-limits check reported zero overages and an existing near-limit mutations package.

The behavior follows the sheet-range rule described in [Microsoft's 3-D reference documentation](https://support.microsoft.com/en-au/excel/create-a-3-d-reference-to-the-same-cell-range-on-multiple-worksheets). This audit covers rewriting and retaining the formula in the workbook. It does not execute full 3-D formula evaluation or the browser route.
