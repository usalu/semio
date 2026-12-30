# Original XML quantity and position text editing

The browser preservation codec now updates existing GAEB X83 quantities while keeping the request unpriced. It also updates simple position titles and descriptions in GAEB X82/X83 and supported ÖNORM ONLV files. A text-only edit retains the original quantities, prices and commercial calculations. Supported edits to monetary fields in X82 and ONLV still update native totals through the existing verified calculation path.

Foreign files keep their source XML outside the edited scalar or uniform paragraph sequence. Existing single formatting runs retain their markup. Uniform plain paragraphs can grow or shrink. Changes to mixed formatting runs, images, catalog-wide common descriptions, derived X83 quantities, missing fields, structure and signatures require work in the appropriate source editor. An exact regenerated Semio document can use its existing companion mechanism to add an editable field or paragraph and keep shared identifiers and metadata. Exact source regeneration is required before that path is used. Every output is decoded and compared to the requested Tender before release.

The preservation codec retains UTF-8/UTF-16 byte order and BOM, ISO-8859-1, and Windows-1252. Character references carry new Unicode characters outside the source single-byte repertoire. The source encoding declaration remains intact. Unknown or contradictory encodings are rejected.

Six added preservation tests and 42 combined XML tests passed. Libxml2 validated six patched GAEB 3.4 X83 fixtures, including both UTF-16 byte orders, ISO-8859-1, Windows-1252, and a paragraph-count edit. It validated the patched ONLV fixture, a quantity edit to the independent BVBS GAEB 3.3 X83 sample and a title edit to the Getzner HB ONLV supplier draft. The worker's existing original-file preservation route invokes this codec.

- [Official GAEB exchange schemas](https://www.gaeb.de/de/service/downloads/gaeb-datenaustausch/)
- [BVBS reference X83](https://www.bvbs.de/wp-content/uploads/2024/05/Pruefdatei-GAEB-DA-XML-3.3-Bauausfuehrung-V-04-04-2024.zip)
- [Official Austrian Standards ONLV schemas](https://www.austrian-standards.at/en/products-solutions/additional-services/download-library/supplements-oenorm-a-2063)
- [Getzner HB supplier draft](https://www.getzner.com/media/9346/download/hb-022_abk-020.onlv?v=5)
