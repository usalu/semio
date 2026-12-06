# XLSX Matrix Sheet Order

The IO matrix XLSX reader previously inspected the first worksheet entry in ZIP order. A workbook can list worksheets in a different order, so its edited-cell assertion could read another sheet. The reader now follows the first workbook sheet's relationship and rejects a missing relationship. The fixture lists the second worksheet first in the ZIP and expects the first workbook sheet's A1 value.

The focused browser regression passed with Chromium's DOM parser and fflate: `SEMIO_HOST_CAPACITY=off repo tools exec bun -- test './🌎️hub/🧪️tests/🚪️io-matrix/🧪️xlsx-sheet.test.ts'` (one test, three assertions). The authenticated XLSX-only Hub matrix waited for the exclusive source snapshot lock and was cancelled to avoid conflicting with the concurrent Hub journey; it was not validated by this run.

The reader now follows the root office-document relationship and workbook worksheet and shared-string relationships, supports both exact ECMA-376 namespace families, and sends only the required XML parts to Chromium. The neutral fixture places the workbook, sheet and shared strings outside conventional paths. Chromium and fflate verified both Transitional and Strict variants and reject missing, wrong-type and wrong-namespace relationships; an unrelated invalid XML member is ignored. The focused test passed with ten assertions. `repo typecheck` could not start because edit-health was waiting for unrelated broken concurrent edits; it was cancelled.

Openpyxl independently read the relocated Transitional workbook in its declared sheet order and agreed with the two A1 values. The package, route and sheet-reader tests passed six tests and 45 assertions together. Strict standalone TypeScript checking passed for the reader module.
