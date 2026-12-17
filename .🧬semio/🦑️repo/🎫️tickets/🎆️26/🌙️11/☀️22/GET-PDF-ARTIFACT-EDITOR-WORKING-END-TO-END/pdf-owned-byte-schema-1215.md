# PDF Owned Byte Schema

The registered snapshot schema now shares a `PdfBytes` definition across the six intrinsic byte fields. The registered definition remains a base64 string for the Rust native wire. The TypeScript owned projection overrides only that definition with an array of integers from 0 to 255. Snapshot parsers, stream parsers and the stream-role AJV oracle use the owned projection; native validators use the registered schema.

The existing language-neutral six-field cases now test both representations with AJV, including byte range rejection and ordinary PDF arrays. All four affected transport, SQLite document, SQLite resource and stream-role suites passed: 24 tests and 248 assertions under pinned local Bun. A repo typecheck was requested but did not complete under host admission and was cancelled; no typecheck result is claimed.
