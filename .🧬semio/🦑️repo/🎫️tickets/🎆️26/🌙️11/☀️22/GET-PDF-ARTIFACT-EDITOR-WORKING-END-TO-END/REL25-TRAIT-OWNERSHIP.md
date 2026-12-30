# Rel25 PDF snapshot trait ownership

Rel25 failed snapshot-2 with E0117 for external traits implemented on the carrier-owned PdfSnapshot and E0116 for an inherent impl in another crate. E0599 for write_sqlite_rows and project_sqlite_database follows the illegal inherent impl. The failed owner files, relative to PDF 1.7 base, are:

* `🚪️io/💾️binary/📸️snapshot/🫴️original.rs`: DslOwnedReceivingField and DslOwnedReceivingRecord.
* `🚪️io/💾️binary/📸️snapshot/🦀️.rs`: ArtifactPack and ArtifactStoreSnapshot.
* `🚪️io/📝️text/📸️snapshot/🫳️borrowed/🦀️.rs`: BorrowedDslRecord and FieldProjectionSource.
* `🚪️io/📝️text/📸️snapshot/🦀️.rs`: ArtifactDsl.
* `🚪️io/🪶️sqlite/📸️snapshot/📄️document/🦀️.rs`: ArtifactSqliteSnapshotHost, ArtifactSqliteSnapshot and inherent PdfSnapshot methods.

The type definition is in `🧬️schema/📸️snapshot/🧬️carrier/📦️packages/🦀️rust/🦀️.rs` via the snapshot source. Snapshot-2 reexports it and mounts the above modules in `🧬️schema/📸️snapshot/📦️packages/🦀️rust/🦀️.rs`. Snapshot-2 directly depends on carrier, so carrier cannot depend on snapshot-2. Reexports do not confer type ownership.

A read-only traversal of normal PDF manifest dependencies found no path from pdf-schema-2, pdf-tests, pdf-diff or pdf-model back to either snapshot-2 or carrier. Adding those existing lower helper crates as carrier dependencies appears acyclic within the parsed PDF manifests, subject to complete workspace and feature verification. Moving the implementations and their helper modules into carrier makes the impls legal but can erase the intended measured compile-footprint benefit. Avoid adding snapshot-2 as a carrier dependency.

A clean minimal carrier strategy is to put the required trait impls on PdfSnapshot in carrier, with expensive algorithms moved behind a lower helper API that operates on model types, field borrows or generic accessors and never depends on carrier. Then carrier depends on that helper; snapshot-2 may depend on carrier and helper. A helper whose signature imports PdfSnapshot from carrier forms a cycle if carrier calls it. SQLite inherent methods must move to the owner or become lower free functions; do not address E0599 by calling an unrelated similarly named trait method. All serialization, native receiving, projection and store traits must be available together on the one actual type; leaving any impl in snapshot-2 preserves the orphan failure.

This is a manifest/source audit only. No Cargo build, workspace graph lock verification or product edits were performed.
