# Older BLOCK_HEADER preview retention

The reader currently skips a preview and raises a loss warning. Existing fixture frames establish known-empty and synthetic nonempty payloads, and the neutral contract distinguishes those from unknown provenance. AC1015, AC1018, and AC1021 have distinct layout values; AC1024 and newer continue to refuse nonempty semantic previews.

The proposed metadata is an optional source version and owned byte array on BLOCK_HEADER. The reader must pass the enclosing main-stream end position into the block reader, check multiplication and addition for overflow, reject an extent past that end before allocation, then read the bytes while retaining the existing nonempty warning. SQLite must store nullable version and BLOB as an atomic pair, including a non-null empty BLOB; the size estimator must account for both. R2010 writing must fail closed for retained legacy preview metadata, and the older writer must refuse any unproved nonempty preview.

The neutral SQLite round-trip and independent SQLite physical check was added at the snapshot test tree. Test-first run 20261228T031815064Z-51522-2ifc17 fails on the missing source-version column. A CRC-valid malformed test frame was generated from the existing 3-byte preview case: the length field now declares 255 bytes while the fixed main extent remains unchanged; CRC was recomputed. It is checked in under the export fixture tree and will be used to verify early extent refusal.

Runtime changes are held for the parent's prepared browser capture. No native compiler or proof has run.

The held script `preview-retention-batch.mjs` validates all 17 exact source anchors before it writes, and includes the schema, native and TypeScript projections, bounded reader, fail-closed writers, estimates and fixture assertions. Dry run 20261228T032243075Z-81560-izpdhs passed Rust Tree-sitter parsing, TypeScript transpilation, JSON parsing and independent SQLite DDL creation. The script was not applied; SQLite round-trip and native compile remain outstanding.

An independent pre-landing probe, run 20261228T033314072Z-21159-80xhuq, used the existing DWG projection plus actual SQLite export/import on an isolated table. SQLite distinguished NULL, zero-length BLOB, and a three-byte BLOB; reimport reconstructed null, [], and [1,2,3]. This does not substitute for the full record test or native compilation. The fixture also covers AC1021 provenance.

To keep the shared in-flight source capture free of a deliberately failing discovered test, the authored test is temporarily named `block-preview.test.ts.pending`. The held batch restores its `.test.ts` name after the coordinated runtime writes; fixtures remain in their normal source locations.

Expanded dry run 20261228T033731073Z-31743-y7z4jw also used third-party GraphQL and protobuf parsers and Ajv to check valid and invalid preview JSON cases. These checks operate on the prepared in-memory batch; they do not mean it has landed.

The held reader now checks both the verified main-stream end and backing byte slice before allocation, then uses a direct aligned copy or a single-pass unaligned bit shift. Dry run 20261228T034006375Z-38946-imn6c1 independently compared every bit offset over 64 payload lengths with a bit-at-a-time oracle. No additional size cap was introduced. Copying is still synchronous and proportional to validated payload size; existing frame CRC verification has its own cancellable bounded frontier. A native execution is still required.

The shared DWG bit reader has a separate held boundary: its public read_bits(u8) returns u64 but does not reject widths greater than 64, so it silently discards high bits and advances the cursor. The scoped DWG caller scan found no variable-width calls and no current caller above 64; this is a primitive robustness gap, not an observed release failure. A later coherent batch should reject a request above 64 before consuming any bits and test widths 0, 64 and 65, including cursor preservation. No live reader edit was made before the source cut.

A further Rust scan across framework and application files referring to DwgBitReader found no variable-width read_bits calls (runs 20261228T043430987Z-93482-84lzgx and 20261228T043519229Z-94903-2vgkl9); this does not exclude external clients of the public API.
