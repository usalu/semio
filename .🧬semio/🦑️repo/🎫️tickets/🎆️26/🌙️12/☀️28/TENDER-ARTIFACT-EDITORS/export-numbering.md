# XML export-copy numbering

`renumberFor(doc, format)` returns the original when the target writer accepts its numbering. For GAEB X82, GAEB X83 and ÖNORM ONLV, it uses the same numbering checks as the writer. An incompatible document gets deterministic codes on an export copy. Every original row keeps its stable ID, order, kind, descriptive fields, unit and amounts. Unnumbered remarks stay unnumbered in the shared model. The helper also retains project and commercial metadata.

Numbered sections keep their original nesting where the format can express it. GAEB mixed scopes gain numbered subgroups only for contiguous ungrouped positions. Synthetic IDs are deterministic and checked for collisions. GAEB caps category depth at five. The ONLV fallback compacts the numbering before reducing depth to fit the 12-character position limit. X83 numbering preserves the source amounts in the copy and leaves the caller’s existing unpriced-export conversion responsible for clearing bid amounts.

Five neutral-fixture numbering tests and 21 combined XML tests passed, with strict TypeScript checking. Libxml2 independently validated five repaired outputs covering X82, X83, ONLV and deep hierarchies. The independent ElementTree check verified the standard XML position codes and order, remark handling, the synthetic group IDs and the absence of priced fields from the prepared X83 export. [Verification script](verify-export-numbering.py)

- [Official GAEB exchange schemas](https://www.gaeb.de/de/service/downloads/gaeb-datenaustausch/)
- [Official Austrian Standards ONLV schemas](https://www.austrian-standards.at/en/products-solutions/additional-services/download-library/supplements-oenorm-a-2063)
