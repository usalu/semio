# 🗂️ AC1018 auxiliary header profile

Added a standalone canonical R2004 auxiliary-header writer from the local ODA specification section 27. It writes target version 25, maintenance, save partitions, legacy stamps, canonical profile words, dates, a 32-bit handle seed or sentinel, a separate educational plot stamp and the terminal values. It rejects save counts outside the two-part range and handle seeds that must use the sentinel. This wire record is separate from the existing AC2009 snapshot profile; it is not integrated into the whole-file writer and the foreign-version guard remains.

A neutral 123-byte fixture exercises a split save count, both dates and a nonzero educational stamp. Independent DataView parsing verified every value and byte position; a Rust regression compares exact bytes and invalid bounds. No native test was run during the held build.

Remaining work includes integrating a version-aware auxiliary semantic model across snapshot, GraphQL, protobuf, TypeScript and SQLite; implementing R2004 header variables, object and entity families, version-specific New/examples, and independent complete-file round trips. Existing class, summary and template slices also remain unintegrated.
