# Manifest plugin tags

The browser manifest exported a missing pluginIdsForTag module. The Rust authority selects manifests by exact tag, sorts IDs in Rust string order and removes duplicates. Another worker restored the TypeScript implementation during this investigation; it matches the Rust semantics, including Unicode scalar ordering rather than JavaScript's default UTF-16 ordering. It was not overwritten.

The Rust manifest also declared a missing plugin-tags test module. Added that file and a shared JSON fixture consumed by Rust and TypeScript. Cases cover duplicate IDs, duplicate tags, omitted tags, exact case, missing tags and a supplementary character ordered after a private-use BMP character. The TypeScript test passed 11 assertions in run 20261226T181340977Z-82182-qdudlg, with AJV validation, lodash deduplication and UTF-8 byte comparison as independent oracles. Rust test compilation and the full release bundle remain unverified; no build was restarted.
