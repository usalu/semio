# Original XML preservation

`preserveXml(original, current)` edits existing native quantity and unit-price fields in UTF-8 GAEB X82 and supported ÖNORM ONLV drafts, cost estimates and tender files. It identifies fields by their namespace-aware XML paths and unique position codes. It preserves all source bytes outside changed numeric tokens, including prefixes, vendor comments, layout, byte-order marks, links, metadata and rich descriptions. It recalculates existing line and supported category and document totals using shared cent arithmetic. It checks the original totals against native quantities and prices and reads the resulting XML back before returning it.

The preservation path rejects edits to project fields, descriptions, units or structure, as well as duplicate or missing numeric fields needed for an edit. It rejects stale totals, signatures, unsupported price breakdowns, discounts, multiple VAT allocations, alternative commercial structures and numeric values requiring rounding. It preserves existing unpriced draft fields when editing a quantity and refuses to invent an offer price field. The operation has no authority to transform an unsupported document into another exchange phase.

Nine preservation tests use the shared tender fixtures and neutral amount expectations. The broader XML and SIA suites bring the combined count to 33. Libxml2 independently validated the two patched X82 files and two patched ONLV files, including category subtotals and prefixed amount tags. The Getzner HB draft accepted a quantity change in position `11.G1.01`, preserved the supplier document, and still passed official ONLV schema validation.

- [Official GAEB exchange schemas](https://www.gaeb.de/de/service/downloads/gaeb-datenaustausch/)
- [Official Austrian Standards ONLV schemas](https://www.austrian-standards.at/en/products-solutions/additional-services/download-library/supplements-oenorm-a-2063)
- [Getzner HB supplier draft](https://www.getzner.com/media/9346/download/hb-022_abk-020.onlv?v=5)
