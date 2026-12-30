# Exact cents in PDF and Layout

The shared model exposes `formatCents` for signed safe-integer cents and publishes exact `taxCents` and `grossCents` with its existing totals. PDF and Layout now format calculated line amounts, section amounts, net, VAT and gross directly from cents. Unit prices retain their original precision. The bound is still the model’s safe-integer cents range.

The [language-neutral fixture](../../../../../../../✏️s/🔌️plugins/📑️tender/🧪️tests/precise-pages.json) includes a positive boundary amount, its negative counterpart, and a gross boundary produced by adding VAT. Before the fix each rendered or laid-out boundary differed by one cent. Now the Layout story values are exact, and PDF.js independently extracts the expected amounts from the rendered PDF text column. Both documents reopen with the original tender data. Thirty-eight tests passed across the precision, page, model and exchange suites. The two changed source files passed strict TypeScript checking.

App callers can use `formatCents(lineCents(row))` for a line amount, `formatCents(sections.get(id) ?? 0)` for a section and `formatCents` with `netCents`, `taxCents` or `grossCents` for calculated totals. Existing numeric amount fields still support callers elsewhere.
