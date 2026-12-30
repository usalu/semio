# GAEB DA XML 3.4 X86 codec

The order codec writes the contract number and date in `AwardInfo/ContrNo` and `AwardInfo/ContrDate`. It keeps them separate from the tender number, bill date, and exchange file date. The owner and contractor each need a name, street, postal code, and city. The owner name must match the tender client after whitespace normalization.

The published schema limits the contract number and postal codes to 20 characters, street and city to 40, and party names to four 40-character lines. The writer wraps names at word boundaries. A name that cannot fit on those lines is rejected. Imported calendar dates may include an XML Schema timezone, and the order model retains the calendar day.

Orders require at least one priced position and carry group subtotals. The reader verifies explicit quantities and unit prices, stated line totals, bill and group totals, and VAT allocations. A position can inherit VAT from an enclosing total. Discounts and other unsupported commercial pricing terms are rejected. The codec writes no supplemental metadata.

The language-agnostic fixture was checked through the native reader and the independent fast-xml-parser reader. All 19 X86, X84, and estimate VAT tests passed in Node, and the touched TypeScript files passed strict type checking. xmllint validated single-rate, mixed-rate, and inherited-rate X86 documents against the GAEB DA XML 3.4 exchange phase 86 XSD and its 2026-09 library.
