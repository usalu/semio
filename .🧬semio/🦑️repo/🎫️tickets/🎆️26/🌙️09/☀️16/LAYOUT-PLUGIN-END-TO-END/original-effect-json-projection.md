# Original Effect JSON Projection

The native JSON Effect projection now declares the nine document-original read and upload variants with the same fields as the kernel domain enum. Nine shared wire cases exercise the canonical camelCase names and fields; the Rust test compares native projection output with serde.

`repo test-file` passed the shared TypeScript contract suite: three tests, including Ajv schema validation and SQLite JSON checks. The native Rust test was not run in this work; the parent is retrying the signed native build.
