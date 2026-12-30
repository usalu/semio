# GAEB X80 and X81 exchange

The browser codec now reads and writes DA XML 3.4 X80 bill-of-quantities catalogues and X81 bills of quantities with their real namespaces and DP values. XML imports identify the two phases separately. Both writers default to native quantities, unit prices, line totals and VAT. The reader prefers an explicit unit price and uses the stated catalogue mean `UPAvg` when the explicit price is absent. Missing numeric fields map to zero. A valid X80 envelope may omit the bill of quantities, which leaves no Tender to open.

`writeXml(doc, "gaeb", "80" | "81", undefined, true)` creates an unpriced copy. It retains quantities, units, numbering, text and commercial restrictions. It clears item and section prices and VAT and excludes native price and total elements. The companion is built from that redacted view and carries no omitted price or VAT values. Exact companion replay restores shared identifiers and supported text while keeping the result unpriced. X84 remains the phase used for bid application.

Five phase tests and sixteen existing XML tests passed, with strict TypeScript checking. Libxml2 independently validated priced and unpriced copies of both phases, the catalogue-average variant, and the schema-valid X80 envelope without a bill. Python ElementTree independently checked phase identities, retained quantities and units, the official price elements, and omission of prices from redacted companion records. [Independent verification script](verify-gaeb-phases.py)

- [Official GAEB DA XML schemas](https://www.gaeb.de/de/service/downloads/gaeb-datenaustausch/)

## Source-preserving catalogue edits

The original-file editor retains every `UPFrom`, `UPAvg`, `UPTo`, `UPWgFrom`, `UPWgAvg`, and `UPWgTo` value in X80, X81 and X82. Quantity edits keep the original price representation. Price edits update a native `UP` when present. When a catalogue has price data but lacks `UP`, the editor inserts an explicit `UP` before the catalogue elements using the source namespace and prefix. Existing catalogue fields, comments, and markup remain intact. The editor continues to reject price insertion into an unpriced source with no native pricing data, ambiguous catalogue elements, unsupported pricing structures and stale amounts.

Eight additional catalogue tests and seventeen preservation regressions passed. Libxml2 independently validated seven edited X80/X81/X82 outputs, including aliases declared on a single catalogue field. ElementTree and Decimal independently verified the preserved catalogue order and values, explicit price placement, and amended line and bill totals. [Catalogue preservation verification script](verify-gaeb-catalog-preserve.py)
