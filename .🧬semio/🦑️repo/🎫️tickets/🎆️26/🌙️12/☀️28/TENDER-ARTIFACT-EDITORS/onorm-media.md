# ÖNORM ONLV embedded media

The ONLV reader extracts native PNG, JPEG, and GIF files from the root graphic table and raster covers from parameter lists. It resolves graphic UUID references against the local table and reports linked position and group codes with their labels. The files retain their complete decoded bytes. Duplicate visible names get deterministic number suffixes. Unsafe or reserved labels receive a neutral filename. An optional callback exposes the corresponding XML payload element for a caller editing the original source.

Austrian Standards publishes a 64 KiB maximum for each encoded raster's decoded content. The importer enforces that limit alongside the product ceilings of 16 MiB per file, 32 MiB total, and 256 files. It checks base64, declared MIME and file signatures, and rejects duplicate graphic UUIDs. The file list includes embedded raster bytes. External BIM container paths and SVG parameter pictograms are outside this raster extraction profile. No URLs or local paths are opened. Graphic links with no corresponding embedded item contribute no file.

The existing attachment viewer now previews static GIF87a and GIF89a images. It checks the signature, GIF data block boundaries, frame count, frame dimensions, and terminator before creating a browser image. Animated GIFs remain downloadable. Browser decoding and the existing size and pixel limits apply to static images.

The tracked ONLV fixture and a parameter-list cover variant validate against the 2021 Austrian Standards XSD. Versions adapted to the 2015 and 2009 namespaces also validate against their publisher schemas and produce identical media results. Node tests checked exact decoded bytes with Buffer's decoder, position context, invalid media and static GIF safety. Sharp independently recognized the neutral static GIF and the two-frame animated sample. Chromium decoded the actual ONLV GIF at its original 48 × 32 px. Strict TypeScript checks passed.

[Austrian Standards A 2063 schema downloads](https://www.austrian-standards.at/en/products-solutions/additional-services/download-library/supplements-oenorm-a-2063)
