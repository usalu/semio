# Native Replica Publication Recovery

The managed installer compiled the replica state, book and engine, then failed in the daemon because the native crate lacked `policy`, `source_digests`, and `upgrade_from_store`. The replica conflict ledger supplied the exact lost native root with SHA-256 `45b0061bb7509910ecd8bc924a61e5d8778b32cf674ee4f312918ad7edc1d5c2`; its recorded winner matched the live source. Its diff restores the publication module and exports, schema-derived policy helpers and generated source digest. The sibling publication source, native schema and build script already exist.

The root and publication module contain all ten externally referenced production and test names checked. The existing TypeScript publication policy fixture passed one test / 19 assertions, and scoped limits passed. These checks do not establish Rust compilation or actual native publication.
