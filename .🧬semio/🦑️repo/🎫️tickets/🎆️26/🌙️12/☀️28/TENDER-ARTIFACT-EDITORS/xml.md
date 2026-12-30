# GAEB and ÖNORM interchange

The XML adapters introduce no third-party runtime dependencies. The GAEB writer supports DA XML 3.4 X82 cost estimates, X83 requests and X84 bids. The ÖNORM writer uses A 2063-1:2021 ONLV cost estimates with native service-group and subgroup numbering or free numbering as appropriate.

## Evidence

- Twelve automated cases exercise shared-field round trips, bid application, native price authority after edits, bad numbering, numeric precision, DTD rejection, malformed XML and the separate X84 bidder address.
- The nested fixture preserves every shared model field in direct X82 and ONLV round trips and proves that external price edits discard stale companion data. Numberless GAEB remarks survive an ONLV exchange without renumbering priced positions.
- Exports passed independent libxml2 validation with the publisher schemas for X82, X83, X84 and ONLV. Both bundled demonstration languages round-tripped exactly as X82 and ONLV and passed the publisher schemas.
- BVBS GAEB 3.3 certification reference inputs for X82, X83 and X84 opened with 34, 43 and 92 total model rows respectively. An independently published Getzner ONLV input passed the Austrian Standards 2021 schema and opened with 136 model rows.
- The importer preserves GAEB numeric and alphabetic position indexes as a separate final component of the position code. The bid merge verifies the position code set and rejects duplicate codes, missing prices, mismatched currency where provided and incompatible supplied quantities or units. It copies unit prices into the original request.

## Scope of the shared model

Rich source markup is projected to plain text. The model stores one VAT rate and does not model GAEB reference descriptions, alternative and provisional items, vendor-specific markup, attachments, price breakdowns, discounts, bidder replies to text inserts or Austrian catalog identity and grouping rules. Third-party exports can omit information that needs the original X83 or ONLV. Treat a supplier file with those features as a shared-data projection and verify it against the original before contract use. X84 bid merge applies the offered unit prices and does not evaluate these additional commercial terms.

X83 contains no offered prices or VAT totals. X84 exports the shared bid subset, requires a bidder address and derives line and group totals from the request quantities. A standalone X84 commonly lacks quantities. Merge it with the original X83 to render priced quantities. Some imported legacy numbering or data requires renumbering or editing before export, especially ONLV free codes longer than twelve characters, missing codes, unsupported units, or quantities and prices exceeding format precision.

A standards-compatible XML comment preserves local IDs, empty dates, equivalent unit spellings, exact authored text and full ONLV labels where native fields have length limits. It also tracks locally unnumbered ONLV remarks, which use distinct NOTE identifiers in the visible document. The comment carries no paid position override. The importer accepts it only when exact regeneration matches the complete file, so an external edit to the standard content takes precedence. A third-party writer may discard comments. The comment is a round-trip aid, not authentication.

## Sources

- [GAEB DA XML schema downloads](https://www.gaeb.de/de/service/downloads/gaeb-datenaustausch/)
- [BVBS certification samples](https://bvbs.de/zertifizierungen/)
- [Austrian Standards A 2063 schema downloads](https://www.austrian-standards.at/en/products-solutions/additional-services/download-library/supplements-oenorm-a-2063)
- [Getzner supplier tender examples](https://www.getzner.com/de/landing-pages/ausschreibungstexte-download)

## SIA interchange

A standalone IfA18 position can retain its original Swiss code when writing X82 even if its E1S record stream omits a main heading. The GAEB writer supplies the required heading as a normal category and removes the projected heading only when a verified Semio XML companion replays the original document. Main headings present in the E1S record stream retain their original title and placement. ONLV accepts free-form Swiss codes and maps compatible unit spellings. Its mandatory client, number and title fields use an em dash where E1S has no corresponding value, with the original empty values restored via the verified companion. The ONLV writer rejects Swiss quantities requiring three decimal places. Currency and unit price retain their values across representable exports. Automated tests use `sia-cases.json` and assert edited XML ignores stale companion data. Libxml2 independently validated the resulting `swiss.x82` and `swiss.onlv` against the official GAEB and ÖNORM schemas. 

The CRBX writer projects long project labels to the E1S widths and assigns unsupported numbering to unused Swiss reserve chapters without overwriting existing codes. The Semio attachment restores externally sourced identifiers and longer labels only when it regenerates the verified E1S member. Tests validate ZIP extraction and checksums with `fflate` and zlib and exercise the 11-, 30-, and 60-column boundaries, more than 900 positions and a stale price edit. Non-CHF currencies are rejected pending explicit currency conversion outside the codec. The reserve numbering follows the [CRB reserve positions guide](https://www.crb.ch/_Resources/Persistent/6/a/e/2/6ae2856c4124804ff67907159f784bba3b7d9d4c/Merkblatt_02_2020_de.pdf) and the [IfA18 scope](https://www.crb.ch/de/aktuelles/intuitiver-einstieg-in-die-kostenermittlung-nach-ebkp-methodik).
