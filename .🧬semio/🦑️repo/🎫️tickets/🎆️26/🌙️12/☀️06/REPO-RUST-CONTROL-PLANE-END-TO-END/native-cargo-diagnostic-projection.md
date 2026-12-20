# Native Cargo Diagnostic Projection

The native Cargo capture now keeps at most 64 diagnostic rows and 65,536 UTF-8 bytes of retained diagnostic fields per attempt. It counts every observed warning and error, including rows omitted from the summary. Rendered compiler output still goes to the terminal. The byte limit covers the variable-length content of the retained rows, with the separate row limit bounding per-row overhead. The schema owns both limits.

The production Rust projection and SQLite agreed on five neutral cases. Those cases covered exact UTF-8 byte use, oversized rows before and after accepted rows, row exhaustion, and severity counting. The native capture library and test target both type-checked against the completed metadata from the managed release. The new integrated observer test is compiled as metadata and awaits runtime execution in an admitted Cargo test. The independently linked projection ran locally. No new Cargo process or release was started.

A focused test target can use its compiled dependency metadata for cross-crate checking while the host is reserved for a release. The first metadata attempt selected stub archives. Using full metadata with the dependency-compatible serde_json identity resolved it.
