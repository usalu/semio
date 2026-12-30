# Portable archive import follow-up

The active document-transfer-tabs scope imports portable-document-archive and sibling byte-files paths whose directories do not exist. A framework-wide search for decodePortableDocumentArchive, encodePortableDocumentArchiveParts, archiveByteFileStoreV1, collectPortableArchiveFilesV1, decodeArchiveByteFileReferencesV1, and stagePortableArchiveFilesV1 found usage sites but no definitions. The guest-recovery tests still reference the same absent modules.

An existing archive owner is 📡️spr/🧵️channel/📦️archive/📦️portable/🟦️.ts. It exports stagePortableArchive, publishPortableArchive, and openPortableArchive with paged sources, authorized content closure, and store interfaces; it does not export the missing API. A simple import-path change cannot resolve the symbols or preserve behavior. The scope requires integration with this existing owner and its byte-file store, coordinated with its author, or restoration of the actual owned source if its author identifies a legitimate location. No substitute modules, path edits, or build were made.

## Implemented document envelope

After coordination with the exchange owner, added the schema-first SEMIODP1 envelope at 🧰️framework/🔨️modules/🗃️portable-document-archive. It represents the canonical document plus sorted unique BLAKE3-addressed chunks, with per-archive and per-chunk integrity, 64 KiB blob/read bounds, a 65,536 chunk count and 2 GiB envelope bound. Decoding validates framing, order, digests and exhaustion with progress and cancellation. The exchange owner separately verifies authorized closure before storage.

The neutral fixture records exact wire bytes and is checked with Ajv and independent @noble/hashes BLAKE3. repo tools exec --light bun -- test ./🧰️framework/🔨️modules/🗃️portable-document-archive/🧪️tests/🟦️.test.ts passed 3/3, including corruption, duplicate inputs, trailing data, bounded reads and cancellation. Existing scope and other authors files were not edited. The synchronous encoder follows the existing caller contract; a full combined exchange integration test remains with the exchange owner.

## Contract and memory review

The earlier chunk-record description above was superseded before release. The existing guest-recovery tests require complete logical records {reference, bytes: Blob}; the envelope now encodes that shape, with canonical semio-blob URLs in sorted unique order and sizes checked against each URL. Decode retains the canonical document buffer and immutable Blob slices for attachments; it does not retain attachment byte arrays. The exchange owner validates the complete authorized set and recomputes each byte-file root before pinning. Thus attachment content integrity is checked at staging, not during envelope parsing.

The existing Blake3Hasher incrementally hashes document data as it is read in BYTE_CHUNK_BYTES segments; the canonical byte-reference owner defines that constant as 65,536. The existing synchronous encode API still hashes the document synchronously. An isolated strict TypeScript 5.9.3 test of the ArrayBuffer/BlobPart conversion returned zero diagnostics. The updated logical-file neutral fixture and focused test passed 3/3 with the independent Noble BLAKE3 oracle, bounded read and mid-progress cancellation.

## Canonical portable browser owner

The later transfer scope and guest-recovery tests select the existing SEMIOAP1 portable archive, not the provisional SEMIODP1 envelope. Added 🌐️browser/🟦️.ts under the canonical portable owner: immutable Blob source reads are bounded by PAGED_BLOB_BYTES; open returns canonical document bytes and a restore method that delegates authorized-root verification to openPortableArchive; stage delegates framing and authenticated closure walking to stagePortableArchive and accumulates bounded immutable Blob pages. Cancellation and progress use the caller control. No ShellHost source or tests were edited.

The focused repo tools exec --light bun -- test command for 🌐️browser/🧪️tests/🟦️.test.ts passed 3/3: language-neutral exact SEMIOAP1 bytes and schema, independent Noble BLAKE3, unauthorized/corrupt/truncated inputs, repeated roots, bounded 64 KiB reads, progress and cancellation.

The earlier draft framework portable-document-archive directory has no live product imports in the inspected framework TypeScript, but also contains separately authored Rust and test files created concurrently at 22:17 UTC with their own incompatible carrier contract. They are not ours to delete. Cleanup needs coordination with that author; the provisional files remain.
