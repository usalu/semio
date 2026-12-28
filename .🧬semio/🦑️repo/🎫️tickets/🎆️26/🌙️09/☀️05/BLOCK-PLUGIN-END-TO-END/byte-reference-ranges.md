# Verified byte ranges

Rust exposes `ByteTreeReader::range(&file, from, to)` and TypeScript exposes `readByteFileRange(file, from, to, load, options)`. Bounds are half-open; empty ranges perform no loads. Each visited blob is checked for its required size and BLAKE3 address. Unrelated subtrees are skipped. Existing full-file entry points use the same traversal.

The shared fixture covers empty, within-chunk, chunk-boundary, full-file and two-level node-boundary intervals. The TypeScript tests independently construct the tree with `@noble/hashes` BLAKE3; Rust checks the same published roots. Both tests verify requested bytes and loaded-blob counts, invalid bounds and corrupted visited data; TypeScript also checks cancellation.

The repository-managed light verifier passed: one isolated production Rust reader test with the real hash library and all 11 TypeScript suite tests. The native repo test-file and typecheck requests did not return after several minutes and their waiting task was stopped. `repo show projects` could not read its missing sealed graph partition; blocker g1-m16-1173 records the tooling issue.
