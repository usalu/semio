# GAEB X84 bidder identity and commercial checks

The browser reads bidder identity from the contractor’s four address-name lines. It reads the offer date from AwardInfo/BidDate and falls back to the file creation date in GAEBInfo/Date when the offer date is absent. The fallback describes file creation rather than e-procurement receipt. Explicit dates are calendar-checked and retain their lexical date when an XML timezone is present.

The X84 phase keeps its source metadata independently of the GAEB estimate/request companion path. Merge requires that original X84 metadata, aligns quoted prices and supplied quantities with the request, and checks quoted line totals, section totals, VAT, the single VAT allocation and the overall total. Monetary assertions are checked with exact decimal line rounding and integer-cent subtotal accumulation. Unsupported options, discounts, markup, priced subdescriptions, alternate totals and ambiguous VAT allocations produce explicit refusals. An explicit zero unit price remains usable. A position marked not offered cannot also supply offered amounts. Optional unit price components must add up to the quoted unit price.

The neutral fixture includes multi-line Unicode-capable contractor identity, a leap-day offer with a timezone, a distinct file creation date, and an independently parsed VAT allocation. It covers conflicting amounts, excessive precision, modified offers and rejecting a companion-based metadata bypass. The focused browser-format and compatibility suites passed 46 tests. Strict TypeScript checks passed for the app and worker.

Independent Python ElementTree extraction agreed with the plugin on bidder, date and all 163 price values from three BVBS X84 certification files. The GAEB 3.2 and 3.3 AVA files each contain 68 priced positions. The GAEB 3.3 construction file contains 27. All three are schema-valid with xmllint, and their unsupported commercial terms prevent an automatic price merge. xmllint likewise validated the neutral sample against the official GAEB 3.4 X84 schema.

The old 3.1 certification examples use GAEB’s shared 200407 namespace. The phase-specific namespace support was retained for this change.

- [Official GAEB schema packages](https://www.gaeb.de/de/service/downloads/gaeb-datenaustausch/)
- [GAEB DA XML 3.3 technical documentation](https://www.gaeb.de/wp-content/uploads/2021/07/Fachdokumentation_GAEB-DA-XML_3.3_2021-05.pdf)
- [BVBS certification documents and sample files](https://bvbs.de/en/zertifizierungen/)
