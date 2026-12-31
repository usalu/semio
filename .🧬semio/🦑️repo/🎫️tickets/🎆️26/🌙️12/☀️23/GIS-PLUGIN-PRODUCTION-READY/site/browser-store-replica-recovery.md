# Browser store replica recovery

The local readable entry imported four absent files. Fleet listing found all four on g1-m15; several other checked peers had only the entry. The m15 entry matched local SHA-256 `7641b8561e46826726cb2573146420d97c9fad145bb03f00f8b6f5dde43516bc`. Mesh receipts under `🗑️generated` preserve owner bytes and hashes.

The m15 archive dependency matched local, but its history head additionally exported `crc32cUpdate`, required by the recovered deflate module. Following integration authorization, all four owner files were created only after hash checks and confirming their absence. The sole head difference was transplanted after checking the entire local head hash. Owner test files and JSON/schema fixtures were also restored only after hash verification.

Focused tests passed: the existing readable suite had 2 tests and 13 assertions (run `20261231T201444100Z-39440-p84w29`); the owner deflate and metadata suites had 8 tests and 470,081 assertions, including native zlib and incremental CRC32C (run `20261231T201529791Z-43922-0hsy6h`).
