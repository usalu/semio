# Worksheet cell presentation

The editable worksheet renders cached formula results for general cells and applies supported number formats to numeric caches. A formula with a cached empty string presents a blank cell. Cached errors remain visible. Literal text displays its stored spelling and uses an apostrophe in the draft where typed input would otherwise interpret the text as a formula or another literal type. A formula without a cached result continues to display its source.

The grid and the clipboard's plain-text lane share a worksheet-value formatter. Clipboard source packets still carry canonical formulas and typed cell input. Worksheet display formatting supports the built-in decimal, grouped and percentage styles verified in the number-format fixture. The clipboard's existing invariant text lane continues to use unformatted value strings.

LibreOffice independently produced the six expected displayed values in both languages, including the decimal separator, formula error and empty-string result. The test oracle uses explicit number-format locale tags to control the LibreOffice CSV export locale and places a marker in the second column to retain the row carrying an empty formula result. The neutral fixture also specifies the editable source for native projection coverage. The native mounted, editor and clipboard checks are tracked separately.

Style references are read from the same positioned cell that supplies the revision. The editor combines those references with one styles-part parse per occupied viewport and no additional worksheet traversal for formatting. The projected number format keeps the existing typed value and original address revision as edit authority. The native editor suite passed 50 tests. The browser case exercises opening a real XLSX, displaying a cached result, focusing the raw formula, changing a dependency with session-local decimal punctuation, and checking the saved formula and numeric cache through openpyxl.

Openpyxl's coordinate parser independently verified four visible addresses and style references, including implicit coordinates, the first duplicate cell, a foreign attribute and a malformed style index. The latest React editable-control suite passed all 134 tests. Both focused native WGPU checks passed, covering explicit empty presentation and a focus/blur sequence that emits only a changed draft. All six patch-page retirement tests passed using the measured native structure sizes.

The time formatter recognizes the built-in clock formats 20, 21, and 45, and the elapsed-hour format 46. LibreOffice reproduced the seven neutral cases with the published format codes supplied explicitly, including minute display with hidden seconds, clock time at midnight, and elapsed hours greater than 24. The exact-code check continues to exclude mismatched workbook overrides.

The calendar formatter uses the workbook's namespaced `workbookPr` value to select the 1900 or 1904 system for built-ins 14 and 22. Openpyxl independently matched all ten real calendar fixtures, including both epochs, February 1904, and the maximum calendar date. The remaining fixture covers Excel's fictitious 1900 leap day. The displayed formats follow the published SpreadsheetML codes. The 1900 and 1904 systems differ by 1,462 days. [Date systems in Excel](https://support.microsoft.com/en-us/excel/date-systems-in-excel) · [Excel's 1900 leap-year behavior](https://learn.microsoft.com/en-us/office/troubleshoot/excel/wrongly-assumes-1900-is-leap-year) · [SpreadsheetML format codes](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-oi29500/17d11129-219b-4e2c-88db-45844d21e528)

An over-length cached result is clipped only in the inline visual preview. The exact cache stays available in the workbook and Details, and the full reference draft is independent of the preview.

The worksheet model now distinguishes an explicit empty string cache from an omitted cache or an empty numeric value node. A round-trip law saves and reopens those three cases and uses Calamine to read their preserved formula sources. All 53 editor tests passed after the date, time and cache round-trip additions.

## Read-only worksheet grid

The shared cell presentation now drives the read-only grid in Base, Strict, and Transitional. A cached formula displays its result using workbook styles and the session locale. Signed numeric text, empty string results and cached errors retain their own display semantics. Uncached formulas remain visible as expressions. The viewport streams the first physical cells directly into its lookup, prepares workbook number formats once only if a displayed value is numeric, and reads those style indexes without minting edit revisions.

All 12 viewer laws, 2 number-format laws and 5 presentation laws passed on macOS. LibreOffice reproduced the six presentation values in each of English and German.
