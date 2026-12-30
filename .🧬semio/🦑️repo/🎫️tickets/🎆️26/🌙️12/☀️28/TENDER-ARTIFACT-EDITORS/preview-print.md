# Large bill preview and printing

The [independent print check](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/print-range.mjs) reproduced a filtered list printing one row of a 237-row bill with the whole bill's totals. Browser printing from Positions and Preview now includes the full committed bill. A notice explains this scope when the list is filtered, collapsed or paginated. Preview displays 100 rows at once with first, previous, next and last controls and direct row navigation. The screen range is independent of page breaks in the PDF and Layout proof. The separate print tree is created before printing and removed afterwards.

PDF.js checked Chrome's actual printed PDFs for 237 ordered position titles in both languages from the filtered list and the last preview range. It also checked the invitation for omitted pricing. German unit prices, quantities and VAT rates now use the same decimal separator as totals. The regression fixture caught the original inconsistent rendering. Both language runs passed.

The [system test](verify-system-print.mjs) in Firefox 162 and the macOS WebKit view checked synthetic beforeprint and afterprint events, complete row counts and ordering, invitation price suppression and cleanup. An initial probe relied on the CSS focus pseudo-class in background windows. The final check waits for the selected row to acquire a tab index and verifies it against the document's active element. Both passed.

In [the scale probe](preview-scale.mjs), Chrome switched to Preview and measured its layout for a 10,000-position document in 8.3 ms at 1440 pixels, 8.4 ms at 375 pixels and 8.2 ms at 320 pixels. These are individual local runs. Each rendered 100 rows without horizontal page overflow and jumped to row 9,999. Mobile sizes were emulated. Native print preparation still requires materializing the full bill.


A second run on the staged Pages folder measured 10.4 ms, 7.7 ms and 8.0 ms at the same respective widths. The axe-core WCAG 2.0 and 2.1 A and AA checks after the row jump reported no violations on these three screens. Chrome also passed its manifest and offline installation checks on the final files.

## PDF and Layout language checks

German and English PDF and Layout publication now use the same decimal conventions as the browser's print preview. Editable Layout numbers preserve the decimal digits of the source value and accept either decimal separator on import. The independent [PDF.js check](verify-large-pdf.mjs) extracted all 92 pages from each of eight publications of the large bill. In both languages, Tendering, GAEB, ÖNORM and CRBX yielded all 1,000 position codes in order, 1,000 quantities and unit prices and a gross total of CHF 379,031.03. A separate [native output check](verify-native-publications.mjs) verified 44 PDF and Layout round trips. The [published file tests](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/print-locale.test.ts) compare both display languages against the fixture, independent currency rounding and PDF.js.

After these publication changes, the final Pages files passed offline scope checks in Chrome, Firefox and WebKit. The same three preview widths measured 7.5, 7.8 and 7.7 ms and passed the axe scans.
