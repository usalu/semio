# Portable document archive recovery

Restored the two missing portable archive and byte-file owners from g1-m21, with SHA-256 verification and exclusive creation, along with their schema and authored fixtures/tests. Both modules load through Bun. The focused suites passed 13 tests and 39 assertions, covering an independent little-endian fixture, malformed extents and quotas, duplicate references, verified byte-file staging and cancellation rollback.
