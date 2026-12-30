# Rel25 SQLite orphan ownership

The failed snapshot-2 compile reported E0116 for the PdfSnapshot inherent SQLite projection and E0117 for both ArtifactSqliteSnapshotHost and ArtifactSqliteSnapshot implementations. The projection in 🚪️io/🪶️sqlite/📸️snapshot/📄️document/🦀️.rs calls the SQLite projection siblings and text snapshot owner. Their foreign traits must be implemented in the crate that defines PdfSnapshot; moving only its private helpers cannot make the implementations legal.

The coordinator selected the legal source ownership: restore PdfSnapshot and its binary, text and SQLite implementations to snapshot-2, retaining the carrier only for a separate leaf schema. The coordinator applied the corresponding font crate manifest/root replacement and owns lock synchronization. This audit did not edit product files.

As a read-only check, the historical current-slim graph had no path from its snapshot-2 unit to fonts; the coordinator separately confirmed the same for the failed Rel25 graph. Traversal of the existing pre-synchronization 🌎️hub/Cargo.lock found no snapshot-2 to fonts path across 750 package names. This is not a fresh Cargo metadata or testkit build result; owner changes and regenerated locks still require ordinary compiler validation.
