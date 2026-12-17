# Native Original JSON Codec

Added closed client and server document-original DTOs and bounded JSON encode/decode to the replication frames owner. The codec uses the repository JSON implementation, rejects duplicate or unknown members, bounds text and page size, validates JavaScript-safe integers and link bytes, and rejects progress beyond its total. Binary socket frames and live routing are unchanged.

The existing neutral wire fixture passes two Rust tests covering all variants and invalid cases. The independent Ajv 2020 schema oracle passes 12 assertions. `repo test-rust` was blocked by the installed repo binary's stale tool-registry contract; the authorized native Cargo fallback passed both tests using the toolchain rustc with the wrapper disabled. `repo test-file` passed the Ajv oracle.
