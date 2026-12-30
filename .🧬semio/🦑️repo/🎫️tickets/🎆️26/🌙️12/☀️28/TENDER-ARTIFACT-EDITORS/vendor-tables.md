# Supplier tables

Use **Import → Choose file** or drop a supplier XLSX, CSV or TSV file. The Tender workbook and standard Tender CSV continue through their own import checks. The column mapper is for other tables.

## Review a schedule

1. Choose a worksheet, or confirm the separator and encoding. CSV and TSV accept UTF-8, BOM-marked UTF-16 and an explicit Windows-1252 option.
2. Inspect the source rows and column letters. Go to a row or page through the input. The preview abbreviates long cells to 150 characters. Import uses the full cell. Select the first and last data rows, excluding headings, subtotals and footers.
3. Check the English and German header suggestions. Assign each column at most once. Map the position title and any codes, descriptions, units, quantities, prices, VAT rates, row kinds or stable IDs. A section needs an explicit kind and empty quantity, price and VAT cells. A missing kind creates an item. Blank prices and quantities become zero. An empty line VAT inherits project VAT.
4. Choose the decimal mark for the selected cells. Excel numeric cells use dot notation. Percentage-formatted VAT values use percentage points. Check the project details, enter an explicit three-letter currency and check project VAT before review.
5. Inspect the positions and recalculated totals. Use **Change mapping** to return without losing the selections. If other sheets, populated columns or non-header data rows were left out, the document carries a commercial warning. Review the original terms and explicitly accept the simplified estimate. Keep the original in History to recover the exact source file.

## Verification and limits

- A supplier table with German column labels, text identifiers, a section, decimals and two items survived conversion to Tendering, X80, X81, X82, ONLV, CRBX, Layout, PDF, XLSX and CSV. Each reopened document matched all the mapped data and CHF 25.95 gross.
- Openpyxl generated the independent XLSX fixture. Tests cover sparse cells, alternate sheets, styled percentages, unsupported cells, formula caches, malformed profile guards, dates as project metadata, locale numbers, ragged CSV, multiline text, exact precision and row limits. D3 DSV and Decimal.js supply independent checks.
- Chrome verified worksheet switching, rejection of mapped formulas, cancelling without changing the open project, accessibility, mapping edits, simplified-estimate confirmation, a new project and recovery of the original file. Installed Firefox and system WebKit independently selected another worksheet and reviewed a CSV with EUR 110.50 net and EUR 132.60 gross. Both returned to the mapper with project VAT intact.
- In one local Node test, a 10,000-position CSV took about 42 ms to read, under 1 ms to fetch the last preview window, and 245 ms to map and validate. The browser holds the parsed sheet in a worker. Closing the dialog stops the worker. Only 12 source rows at a time are sent for preview.
- File size is limited to 32 MiB. Mapping supports up to 100,000 rows, 256 columns and one million cells, measured as the bounding rectangle for a worksheet. Formulas must be replaced with plain values before mapping them. Only literal values are read. Check leading zeros stored as display formats and date or currency formatting in the original. The mapper does not apply discounts, execute formulas, import drawings, infer contractual conditions or treat vendor data as a response to an issued request. Each worksheet is mapped separately.
