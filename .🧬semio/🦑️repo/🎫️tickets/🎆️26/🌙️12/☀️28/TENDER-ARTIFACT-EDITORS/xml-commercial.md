# Commercial GAEB and ONLV exchange

The browser GAEB reader now uses the explicit catalog mean unit price `UPAvg` when an X82 estimate has no `UP`. It reads VAT from line, group and bill fields, including `VATPart`. Both XML readers enforce a single representable VAT rate and reject ambiguous collections of bills or prices. GAEB rejects inconsistent exchange-phase markers. ONLV rejects a position containing both priced and unoffered fields.

GAEB provisional positions excluded from totals, alternative positions, markups and discounts produce commercial diagnostics. ONLV produces diagnostics for optional positions and discounts. Both formats report differences between published amounts and derived shared amounts. These diagnostics are available through `xmlCommercial` for consumers displaying source analysis. Optional units, quantities and prices remain in the shared projection. The common Tender model has no field to encode excluded position totals or multiple tax bases, so the shared projection cannot be treated as the original commercial calculation for those documents.

X84 prices apply to unique request position codes only. When the source includes amounts, the merge verifies line, category and bill totals against the request quantities. It imports an explicitly stated bid VAT when the request has no nonzero rate, and it rejects a differing nonzero request VAT. It rejects known unsupported discount, markup and alternative-position terms before applying prices. X84 source metadata survives the existing browser worker protocol. Request-side diagnostics on a parsed document must be transferred separately if used after a worker or storage boundary.

Six additional regression tests use the shared language-neutral `formats/tests/commercial.json`. Forty-one tests passed with the XML, preservation and SIA suites, and strict TypeScript checking passed. Libxml2 independently validated four commercial X82 examples, the discounted X84 example and the mixed-VAT ONLV example using publisher XSDs. The valid mixed-tax files are intentionally rejected by the shared model. The BVBS 3.3 construction X83 still opens with 43 rows and three commercial diagnostics. The two Getzner ONLV drafts still open with 136 and 118 rows.

- [Official GAEB exchange schemas](https://www.gaeb.de/de/service/downloads/gaeb-datenaustausch/)
- [BVBS reference X83](https://www.bvbs.de/wp-content/uploads/2024/05/Pruefdatei-GAEB-DA-XML-3.3-Bauausfuehrung-V-04-04-2024.zip)
- [Official Austrian Standards ONLV schemas](https://www.austrian-standards.at/en/products-solutions/additional-services/download-library/supplements-oenorm-a-2063)
- [Getzner supplier tender examples](https://www.getzner.com/de/landing-pages/ausschreibungstexte-download)
