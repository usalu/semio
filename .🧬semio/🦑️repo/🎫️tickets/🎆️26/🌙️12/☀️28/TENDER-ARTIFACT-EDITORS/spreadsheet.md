# Editable spreadsheet exchange

Tender exports an Office Open XML workbook with a Project sheet and a Positions sheet. The profile marker and column names are stable interchange identifiers. The Project sheet stores title, reference, client, currency, issue date, and VAT percentage. Positions retain native IDs, types, codes, titles, descriptions, units, quantities, and prices. The workbook displays calculated line amounts and project totals with a formula and a cached value. Imported amounts are recalculated from validated source fields.

The importer handles ZIP32 stored and deflate parts, internal Office relationships, inline text, shared strings, and Excel date serials. It accepts reordered position columns and new rows with blank IDs. Fields containing formulas, duplicate IDs, malformed coordinates, invalid cell types, or invalid tender data are refused. The workbook is bounded to 32 MiB of expanded parts and 99,999 positions. Neither the importer nor the exporter needs a spreadsheet runtime library. [Microsoft SpreadsheetML structure](https://learn.microsoft.com/en-us/office/open-xml/spreadsheet/structure-of-a-spreadsheetml-document) · [Worksheet formulas](https://learn.microsoft.com/en-us/office/open-xml/spreadsheet/working-with-formulas)

The workbook is an exchange profile for the common tender fields. Arbitrary spreadsheets require mapping to the Project and Positions sheet structure. Formatting, comments, charts and user formulas do not travel into Tender. Spreadsheet engines can also recalculate fractional amounts using their own floating-point behavior. Tender computes authoritative localized amounts from its validated decimal model.

## Verification

- Five tests passed, including exact round-trip, string literals beginning with an equals sign, ZIP bounds, cancellation, rich shared strings, a compressed workbook edited by openpyxl, and formula refusal in editable cells.
- Openpyxl independently read the workbook and confirmed currency, the leading-zero project number, native position IDs, line formulas, and cached totals. It saved modified project data, a typed Excel date, a negative quantity, and an appended item. Tender imported those edits successfully.
- Strict TypeScript checking passed for the spreadsheet codec.
