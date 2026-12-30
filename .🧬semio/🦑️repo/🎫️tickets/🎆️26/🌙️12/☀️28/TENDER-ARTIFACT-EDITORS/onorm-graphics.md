# Native ONLV graphics export

The ONLV writer adds PNG, JPEG, and GIF files to the native root graphic table. Graphics are linked by UUID to zero-based item positions. Sections and preliminary remarks do not consume an item index. The insertion leaves titles, descriptions, quantities and commercial data intact for free and grouped positions, including positions without a long description.

Filenames are preserved exactly, including supported extension spelling, letter case and Unicode. Names must be portable and fit the publisher's 60-character graphic label. The exported profile allows 256 images, each within the 64 KiB limit defined for ONLV rasters. The declared type must match the file signature and filename.

The optional Semio metadata remains verifiable. The graphic table and position links can be removed only if regenerating those additions reproduces the original XML byte for byte. The original XML's other bytes, including its metadata comment, are preserved. Replacing a raster in place retains its graphic identity and continues to verify the original projection. Existing foreign graphics or digitally signed sources cannot be overwritten by this exporter.

All 22 targeted tests passed, including original position and project metadata restoration, case-sensitive filename retention, media replacement, and invalid input handling. Strict TypeScript checking passed. Ten free and grouped estimates, requests, and bids validated with xmllint against the Austrian Standards 2021 ONLV XSD. Python XML parsing and Pillow independently resolved all graphic UUIDs and decoded PNG, JPEG, and GIF data as declared.

[Austrian Standards A 2063 schema downloads](https://www.austrian-standards.at/en/products-solutions/additional-services/download-library/supplements-oenorm-a-2063)
