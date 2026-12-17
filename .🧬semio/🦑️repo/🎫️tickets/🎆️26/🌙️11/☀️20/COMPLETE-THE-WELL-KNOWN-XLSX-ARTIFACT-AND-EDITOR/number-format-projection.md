# Cell Number Format Projection

The schema-owned, editor-wired number format projection follows the workbook styles relationship under Strict and Transitional relationship types, resolves the target against the workbook part, and reads `cellXfs`, optional parent `cellStyleXfs` and `numFmts`. It exposes the original style index, effective format ID and known built-in or exact custom format code, plus the stored parent index and apply flag. Unrecognized or locale-specific built-in IDs have no invented code. Missing cells return no metadata and invalid style references return errors. Source package and numeric value are read only.

The checked-in `openpyxl.xlsx` is the independently authored source from the existing cross-workbook style oracle; its custom format, style index, and numeric value are checked against the neutral JSON fixture. A synthetic test covers both styles relationship profiles, a relocated relative part, a parent number format and an explicit flag.

Excel interprets a cell XF apply flag as the relationship to subsequent parent style changes, so an explicit stored child format takes precedence; when that field is absent, a referenced parent supplies it if that parent enables number formatting. See [Microsoft's OOXML interoperability notes](https://learn.microsoft.com/en-us/openspecs/office_standards/ms-oi29500/68362a4b-5589-4504-b566-e8154dce1de3). This does not yet resolve row/column formatting, conditional formatting, or render the number. The projection currently scans worksheet cells and constructs style inventories synchronously; it is not suitable for a paid retained turn without bounded preparation.

Tests were added to `editor_laws` under `number_format_projection`; Cargo testing was deferred while the shared builds are active.

## Viewport And Display

`prepare_number_format_window` resolves the style table once and visits the worksheet once, retaining only selected cell coordinates and their style indices. The caller reuses the already-selected worksheet address; this is synchronous and still traverses the worksheet, so it is not a bounded paid scheduler turn. The grid retains the canonical editable text, and supplies a separate idle presentation for numeric cells and numeric formula caches. Unsupported formats or failed style preparation use the original display.

Built-in number formats 1–4, 9 and 10 receive fixed-decimal, grouped and percent display in English or German. The decimal formatter limits the supported size and returns no presentation for nonfinite values, unsupported formats, or custom format overrides; it does not change numeric values. `number-format-display-libreoffice.py` generated both locale views using explicit LibreOffice number-format locale tags and verified all cases in the neutral display fixture, including percent rounding, rounding ties, grouped carries and negative near-zero. All ten cases passed for both languages. Cargo testing remains deferred to the shared test queue.

## Parenthesized Negatives And Scientific Display

The renderer now handles XLSX built-in IDs 37–40 using the original workbook format codes. English and German displays retain grouping, decimal places, negative parentheses, and the positive spacing specified by IDs 37 and 38. The scientific and engineering notations for IDs 11 and 48 use the same decimal rounding and preserve exponent padding and engineering scaling after rounding. Numeric values and editable formula drafts retain their original semantics. The projection emits text, so the Red hint has no color effect here.

LibreOffice verified all 24 display cases in English and German. The standalone production-code oracle matched all 48 outputs and measured two allocations for representative grouped fixed-decimal presentation. Rounding storage is fixed and output capacity is quoted once.

## Selected styles and additional built-in displays

The editor and viewer request formats only for visible numbers and numeric formula caches. The style reader walks XML names in physical order, borrows unchanged namespace scopes, deduplicates selected indices, and resolves format codes solely for requested entries. Its window law verified that requesting one duplicated style leaves the other valid style unmaterialized. Openpyxl independently confirmed the two source style IDs and the custom format text.

Built-in fraction, abbreviated-date, 12-hour clock, and fractional-second formats now use the stored decimal and calendar context. One- and two-digit denominator bounds use continued fractions with the format's padding. English and German month and day-period labels follow the presentation locale. LibreOffice matched all 22 new neutral cases in both locales. The formatted presentation remains separate from the canonical editable value. General custom format presentation and browser qualification of this revision remain open.

## Custom numeric calendar masks

The shared number-format owner now presents custom masks for numeric years, months, days, hours, minutes, and seconds. Calendar field widths, localized date separators, quoted and escaped literals, and case-insensitive field names come from the format code. The same renderer handles stored numbers and numeric formula caches. The editable formula uses the original expression. Unsupported masks still use canonical numeric presentation.

The neutral fixture reproduced LibreOffice's ten outputs in both English and German. The Rust presentation law failed on the previous raw-serial behavior, then passed all fixture rows for both stored numbers and formula caches. The existing built-in presentation law and the 12 viewer laws passed. Number formatting now has its own XLSX inference package. The Wasip2 source census passed all 49 libraries, with the Base application at 3,505 measured source lines.

## Sparse style dependencies

The viewport collects referenced cell styles first, then resolves only those styles' base style indices. Offscreen base elements no longer remain in a vector with their namespace scopes. The custom format reader keeps code references only for IDs the selected styles can use, while validating the full format list for duplicate IDs and malformed records. It preserves independent selection of each cell style's inherited or explicit format.

The sparse fixture selects two cell styles sharing an inherited base, skips foreign namespace elements and unrelated malformed bases, and checks that selecting a malformed base reports an error. Both native window laws passed. Openpyxl independently read the selected styles and confirmed both expected format IDs and the malformed selected base failure.
