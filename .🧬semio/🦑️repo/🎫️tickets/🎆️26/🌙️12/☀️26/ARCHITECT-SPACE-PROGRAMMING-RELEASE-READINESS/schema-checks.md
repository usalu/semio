# Schema and exchange checks

The snapshot guard rejection helper must be exported for shared entity parsers. Diff parser row types are owned by the artifact schema and now reference it directly. Native binary64 fields require an exact unsigned 64-bit bigint word; JSON quantity transport retains its separate decoding behavior. Document-contract tests now check the guard’s actual unknown-property diagnostic.

Verification: the document-contract, transport, parser, and SQLite snapshot suites passed: 119 tests, 0 failures, including strict TypeScript graph checking, Ajv comparisons, and independent SQLite cases.
