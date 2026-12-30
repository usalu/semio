# Manifest plugin tags import

The manifest barrel exported a missing TypeScript module while its Rust twin already implemented exact tag selection, sorted and deduplicated IDs. The missing TypeScript module appeared through concurrent replication during investigation; it implements the same contract, including Unicode scalar ordering. It was not overwritten.

Added a shared JSON fixture and TypeScript and Rust tests for exact matching, omitted tags, duplicates, empty results and Unicode ordering. The Rust test also supplies the previously missing module referenced by the manifest crate. Direct execution of all three fixture cases through the TypeScript function passed. The repository test-file invocation did not return a result after more than two minutes and was cancelled; release verification is owned by the build execution worker.
